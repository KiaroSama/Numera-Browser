"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { Accordion } from "radix-ui";
import { ChevronDown, ExternalLink, RefreshCw, X } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button, Segmented, Switch } from "@/components/ui/primitives";
import { auditProfile, engineLabel } from "@/core";
import { useApp } from "@/lib/store";
import {
  avatarColor,
  avatarInitials,
  cn,
  parseProxySummary,
  sanitizeCookieDomains,
  errorMessage,
} from "@/lib/utils";

function KvRow({ label, value, mode }: { label: string; value: ReactNode; mode?: string }) {
  return (
    <div className="flex items-center justify-between gap-3 px-3.5 py-2.5 text-[13px]">
      <span className="text-ink-2 shrink-0">{label}</span>
      <div className="flex items-center gap-2 min-w-0">
        <span className="text-ink truncate">{value}</span>
        {mode ? <span className="text-[11px] text-ink-muted shrink-0">{mode}</span> : null}
      </div>
    </div>
  );
}

/**
 * GoLogin-exact right-side Quick Settings Drawer:
 * Flat hairline key-value card (`Profile essentials`) with zero button outlines
 * on row values, plain right-aligned `Manual` / `Based on IP` labels,
 * domain-count cookie chips, and 5 borderless full-width accordions below.
 */
export function QuickDrawer() {
  const {
    profiles,
    drawerProfileId,
    setDrawerProfileId,
    openEditProfile,
    updateProfileField,
    refreshProfiles,
    launchProfile,
    stopProfile,
    notify,
  } = useApp();

  const [cookies, setCookies] = useState<Array<{ domain: string; count: number }>>([]);
  const [busyFp, setBusyFp] = useState(false);
  const pendingIpWrites = useRef(new Set<string>());
  const [busyIpProfiles, setBusyIpProfiles] = useState<Set<string>>(new Set());

  const profile = useMemo(
    () => profiles.find((p) => p.id === drawerProfileId) ?? null,
    [drawerProfileId, profiles],
  );

  useEffect(() => {
    if (!profile) {
      return;
    }
    let active = true;
    void api
      .getProfileCookies(profile.id)
      .then((res) => {
        if (!active) {
          return;
        }
        const raw = Array.isArray(res) ? res : res.cookies;
        setCookies(sanitizeCookieDomains(raw));
      })
      .catch(() => {
        if (active) {
          setCookies([]);
        }
      });
    return () => {
      active = false;
    };
  }, [profile]);

  if (!profile) {
    return null;
  }

  const busyIp = busyIpProfiles.has(profile.id);
  const audit = auditProfile(profile);
  const ipBased = new Set(profile.ipBased ?? []);
  const running = profile.status === "running";

  const refreshFingerprint = async () => {
    setBusyFp(true);
    try {
      await api.regenerateIdentity(profile.id);
      await refreshProfiles();
      notify("Fingerprint refreshed.");
    } catch (error) {
      notify(errorMessage(error, "Could not refresh fingerprint."), true);
    } finally {
      setBusyFp(false);
    }
  };

  const toggleIpBased = async (key: string) => {
    const id = profile.id;
    // Each toggle replaces the entire array, so concurrent edits cannot share a stale snapshot.
    if (pendingIpWrites.current.has(id)) {
      return;
    }
    pendingIpWrites.current.add(id);
    setBusyIpProfiles(new Set(pendingIpWrites.current));
    const next = new Set(ipBased);
    if (next.has(key)) {
      next.delete(key);
    } else {
      next.add(key);
    }
    try {
      await updateProfileField(id, { ipBased: Array.from(next) });
    } finally {
      pendingIpWrites.current.delete(id);
      setBusyIpProfiles(new Set(pendingIpWrites.current));
    }
  };

  return (
    <aside
      aria-label={`Quick settings for ${profile.name}`}
      className="w-[410px] max-w-[44vw] shrink-0 h-full border-l border-line-subtle bg-card flex flex-col overflow-hidden"
    >
      {/* Header */}
      <div className="shrink-0 flex items-center justify-between gap-3 px-4 py-3 border-b border-line-subtle">
        <div className="flex items-center gap-2.5 min-w-0">
          <div
            className="h-7 w-7 rounded-full flex items-center justify-center text-[11px] font-medium text-white shrink-0"
            style={{ backgroundColor: avatarColor(profile.id) }}
          >
            {avatarInitials(profile.name)}
          </div>
          <div className="min-w-0">
            <h2 className="text-[15px] font-normal text-ink truncate">{profile.name}</h2>
            <p className="text-[12px] text-ink-muted truncate">
              {profile.folder || "No folder"} · {engineLabel(profile.engine)}
            </p>
          </div>
        </div>
        <div className="flex items-center gap-1 shrink-0">
          <Button
            variant={running ? "danger" : "accentOutline"}
            size="sm"
            onClick={() => void (running ? stopProfile(profile.id) : launchProfile(profile.id))}
          >
            {running ? "Stop" : "Run"}
          </Button>
          <button
            type="button"
            aria-label="Open full profile editor"
            onClick={() => openEditProfile(profile)}
            className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
          >
            <ExternalLink className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            aria-label="Close settings drawer"
            onClick={() => setDrawerProfileId(null)}
            className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      </div>

      {/* Body */}
      <div className="flex-1 overflow-y-auto px-4 py-4 space-y-4">
        {/* Flat hairline key-value card */}
        <section className="rounded-[6px] border border-line divide-y divide-line-subtle bg-panel/40">
          <KvRow
            label="Proxy"
            value={
              profile.proxy?.host ? (
                <span className="inline-flex items-center gap-1.5 min-w-0">
                  {profile.proxy.country ? (
                    <span className="inline-flex items-center rounded-[3px] border border-line bg-panel px-1 py-0 font-mono text-[10px] uppercase text-ink-2 shrink-0">
                      {profile.proxy.country}
                    </span>
                  ) : null}
                  <span className="truncate">{parseProxySummary(profile.proxy)}</span>
                </span>
              ) : (
                "No proxy"
              )
            }
            mode={profile.proxy?.host ? "Manual" : undefined}
          />
          <KvRow label="Operating system" value={`${profile.os} · ${profile.browserVersion}`} />
          <KvRow label="Resolution" value={profile.screen} />
          <KvRow
            label="Timezone"
            value={profile.timezone || "Automatic"}
            mode={ipBased.has("timezone") ? "Based on IP" : "Manual"}
          />
          <KvRow
            label="Languages"
            value={profile.locale || "en-US"}
            mode={ipBased.has("languages") ? "Based on IP" : "Manual"}
          />
          <KvRow
            label="Geolocation"
            value={profile.geo || "Prompt"}
            mode={ipBased.has("geolocation") ? "Based on IP" : "Manual"}
          />
          <KvRow
            label="Coherence"
            value={
              <span
                className={cn(
                  "tabular-nums",
                  audit.grade === "good"
                    ? "text-ok"
                    : audit.grade === "warn"
                      ? "text-warn"
                      : "text-danger",
                )}
              >
                {audit.score}%
              </span>
            }
          />
          {cookies.length > 0 ? (
            <div className="px-3.5 py-2.5 space-y-1.5">
              <span className="text-[12px] text-ink-2">Cookies</span>
              <div className="flex flex-wrap gap-1.5">
                {cookies.map((c) => (
                  <span
                    key={c.domain}
                    className="inline-flex items-center gap-1 rounded-[4px] bg-card border border-line-subtle px-2 py-0.5 text-[11px] text-ink-row"
                  >
                    <span>{c.domain}</span>
                    <span className="text-ink-muted tabular-nums">{c.count}</span>
                  </span>
                ))}
              </div>
            </div>
          ) : null}
          <div className="flex items-center justify-between px-3.5 py-2.5 text-[13px]">
            <span className="text-ink-2">New fingerprint</span>
            <button
              type="button"
              disabled={busyFp}
              onClick={() => void refreshFingerprint()}
              className="inline-flex items-center gap-1.5 text-[13px] text-accent-text hover:underline cursor-pointer disabled:opacity-50"
            >
              <RefreshCw className={cn("h-3.5 w-3.5", busyFp && "animate-spin")} />
              Refresh fingerprint
            </button>
          </div>
        </section>

        {/* 5 clean borderless full-width accordions */}
        <Accordion.Root
          type="multiple"
          defaultValue={["overview"]}
          className="divide-y divide-line-subtle border-y border-line-subtle"
        >
          {[
            {
              id: "overview",
              title: "Profile Overview",
              body: (
                <div className="space-y-3 pb-3 text-[13px]">
                  <div>
                    <div className="text-ink-2 mb-1">Tags</div>
                    <div className="flex flex-wrap gap-1">
                      {(profile.tags ?? []).length === 0 ? (
                        <span className="text-ink-muted text-[12px]">No tags</span>
                      ) : (
                        profile.tags.map((t) => (
                          <span
                            key={t}
                            className="rounded-[4px] bg-panel border border-line-subtle px-2 py-0.5 text-[11px] text-ink-row"
                          >
                            {t}
                          </span>
                        ))
                      )}
                    </div>
                  </div>
                  <div>
                    <div className="text-ink-2 mb-1">Notes</div>
                    <p className="text-ink-row whitespace-pre-wrap break-words text-[12px]">
                      {profile.notes || "No notes yet."}
                    </p>
                  </div>
                </div>
              ),
            },
            {
              id: "proxy",
              title: "Proxy & Location",
              body: (
                <div className="space-y-2.5 pb-3 text-[13px]">
                  <div className="flex items-center justify-between">
                    <span className="text-ink-2">Timezone based on IP</span>
                    <Switch
                      checked={ipBased.has("timezone")}
                      disabled={busyIp}
                      onCheckedChange={() => void toggleIpBased("timezone")}
                      label="Timezone based on IP"
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-ink-2">Languages based on IP</span>
                    <Switch
                      checked={ipBased.has("languages")}
                      disabled={busyIp}
                      onCheckedChange={() => void toggleIpBased("languages")}
                      label="Languages based on IP"
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-ink-2">Geolocation based on IP</span>
                    <Switch
                      checked={ipBased.has("geolocation")}
                      disabled={busyIp}
                      onCheckedChange={() => void toggleIpBased("geolocation")}
                      label="Geolocation based on IP"
                    />
                  </div>
                </div>
              ),
            },
            {
              id: "browser",
              title: "Browser",
              body: (
                <div className="space-y-2 pb-3 text-[12px]">
                  <div className="text-ink-2">User-Agent</div>
                  <p className="text-ink-row font-mono text-[11px] break-all">
                    {profile.userAgent}
                  </p>
                  <div className="flex items-center justify-between pt-1 text-[13px]">
                    <span className="text-ink-2">Do not track</span>
                    <Switch
                      checked={Boolean(profile.dnt)}
                      onCheckedChange={(dnt) => void updateProfileField(profile.id, { dnt })}
                      label="Do not track"
                    />
                  </div>
                </div>
              ),
            },
            {
              id: "storage",
              title: "Storage",
              body: (
                <div className="space-y-2 pb-3 text-[12px] text-ink-2">
                  <div>Startup URLs: {profile.startupUrls || "None"}</div>
                  <div>
                    Extensions:{" "}
                    {profile.extensions ? profile.extensions.split("\n").filter(Boolean).length : 0}{" "}
                    attached
                  </div>
                </div>
              ),
            },
            {
              id: "hardware",
              title: "Hardware",
              body: (
                <div className="space-y-2.5 pb-3 text-[13px]">
                  <div className="flex items-center justify-between">
                    <span className="text-ink-2">Canvas</span>
                    <Segmented
                      value={(profile.canvas || "Noise") as "Noise" | "Off" | "Block"}
                      options={[
                        { value: "Noise", label: "Noise" },
                        { value: "Off", label: "Off" },
                        { value: "Block", label: "Block" },
                      ]}
                      onChange={(canvas) => void updateProfileField(profile.id, { canvas })}
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-ink-2">Audio</span>
                    <Segmented
                      value={(profile.audio || "Noise") as "Noise" | "Off"}
                      options={[
                        { value: "Noise", label: "Noise" },
                        { value: "Off", label: "Off" },
                      ]}
                      onChange={(audio) => void updateProfileField(profile.id, { audio })}
                    />
                  </div>
                  <div className="text-[12px] text-ink-2 pt-1">
                    <div>WebGL: {profile.webglVendor}</div>
                    <div className="truncate font-mono text-[11px]">{profile.webglRenderer}</div>
                    <div className="mt-1 tabular-nums">
                      CPU: {profile.cores} threads · RAM: {profile.memory} GB
                    </div>
                  </div>
                </div>
              ),
            },
          ].map((sec) => (
            <Accordion.Item key={sec.id} value={sec.id}>
              <Accordion.Header>
                <Accordion.Trigger className="group w-full flex items-center justify-between py-3 text-[14px] font-normal text-ink hover:text-accent-text cursor-pointer">
                  <span>{sec.title}</span>
                  <ChevronDown className="h-4 w-4 text-ink-2 transition-transform group-data-[state=open]:rotate-180" />
                </Accordion.Trigger>
              </Accordion.Header>
              <Accordion.Content className="overflow-hidden">{sec.body}</Accordion.Content>
            </Accordion.Item>
          ))}
        </Accordion.Root>
      </div>
    </aside>
  );
}
