"use client";

import { useState } from "react";
import type { JsonValue } from "@/core/api-types";
import { api } from "@/api/endpoints";
import { Button, Input, Segmented, Select, Switch, Textarea } from "@/components/ui/primitives";
import { applyOsPreset, changeLocale } from "@/core";
import type { ProfileRecord, ProxyRecord } from "@/core/types";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

export type EditorTabId =
  | "overview"
  | "proxy"
  | "timezone"
  | "extensions"
  | "bookmarks"
  | "geolocation"
  | "cookies"
  | "advanced";

export function EditorOverviewTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  const { metadata, catalogs } = useApp();
  const versions =
    catalogs?.presets.browserVersions && catalogs.presets.browserVersions.length > 0
      ? catalogs.presets.browserVersions
      : metadata.versions;

  return (
    <div className="max-w-[560px] space-y-5">
      <div className="space-y-1.5">
        <label className="text-[12px] text-ink-2">Operating system</label>
        <div className="flex flex-wrap gap-1.5">
          {metadata.osPresets.map((preset) => {
            const active = (draft.osPreset || "") === preset.id;
            return (
              <button
                key={preset.id}
                type="button"
                onClick={() => update(applyOsPreset(draft, preset.id))}
                className={`h-[32px] px-3 rounded-[4px] border text-[12px] cursor-pointer transition-colors ${
                  active
                    ? "border-accent-text/70 bg-accent-dim text-accent-text"
                    : "border-control text-ink-2 hover:bg-hover hover:text-ink"
                }`}
              >
                {preset.label}
              </button>
            );
          })}
        </div>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div className="space-y-1.5">
          <label className="text-[12px] text-ink-2" htmlFor="ed-engine">
            Launch engine
          </label>
          <Select
            id="ed-engine"
            value={draft.engine ?? "cloak"}
            onChange={(e) => update({ engine: e.target.value })}
          >
            {metadata.engines.map((eng) => (
              <option key={eng.id} value={eng.id}>
                {eng.label}
              </option>
            ))}
          </Select>
        </div>

        <div className="space-y-1.5">
          <label className="text-[12px] text-ink-2" htmlFor="ed-version">
            Browser version
          </label>
          <Select
            id="ed-version"
            value={draft.browserVersion}
            onChange={(e) => update({ browserVersion: e.target.value })}
          >
            {versions.map((v) => (
              <option key={v} value={v}>
                Chrome {v}
              </option>
            ))}
          </Select>
        </div>
      </div>

      <div className="space-y-1.5">
        <label className="text-[12px] text-ink-2" htmlFor="ed-startup">
          Startup URLs (one per line)
        </label>
        <Textarea
          id="ed-startup"
          rows={2}
          value={draft.startupUrls ?? ""}
          onChange={(e) => update({ startupUrls: e.target.value })}
          placeholder="https://example.org"
        />
      </div>

      <div className="space-y-1.5">
        <label className="text-[12px] text-ink-2" htmlFor="ed-tags">
          Tags (comma separated)
        </label>
        <Input
          id="ed-tags"
          value={(draft.tags ?? []).join(", ")}
          onChange={(e) =>
            update({
              tags: e.target.value
                .split(",")
                .map((x) => x.trim())
                .filter(Boolean),
            })
          }
          placeholder="client-a, priority"
        />
      </div>

      <div className="space-y-1.5">
        <label className="text-[12px] text-ink-2" htmlFor="ed-notes">
          Notes
        </label>
        <Textarea
          id="ed-notes"
          rows={3}
          value={draft.notes ?? ""}
          onChange={(e) => update({ notes: e.target.value })}
          placeholder="Notes about this profile..."
        />
      </div>
    </div>
  );
}

export function EditorProxyTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  const { proxies, notify } = useApp();
  const [testing, setTesting] = useState(false);
  const mode: "yours" | "none" = draft.proxy?.host ? "yours" : "none";
  const px = draft.proxy ?? { type: "http", host: "", port: "" };

  const setProxyField = (patch: Partial<ProxyRecord>) => {
    update({ proxy: { ...px, ...patch } });
  };

  const checkProxy = async () => {
    if (draft._new) {
      notify("Save this profile first to test its proxy.");
      return;
    }
    setTesting(true);
    try {
      const res = await api.testProfileProxy(draft.id);
      notify(res.ok === false ? "Proxy check failed." : "Proxy is reachable.");
    } catch (error) {
      notify(errorMessage(error, "Proxy check failed."), true);
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="max-w-[520px] space-y-5">
      <Segmented
        value={mode}
        options={[
          { value: "yours", label: "Your proxy" },
          { value: "none", label: "Without proxy" },
        ]}
        onChange={(next) => {
          if (next === "none") {
            update({ proxy: null });
          } else {
            update({ proxy: { type: "http", host: "127.0.0.1", port: "8080" } });
          }
        }}
      />

      {mode === "yours" ? (
        <div className="space-y-4">
          <div className="space-y-1.5">
            <label className="text-[12px] text-ink-2">Choose saved proxy</label>
            <Select
              value={px.id ?? ""}
              onChange={(e) => {
                const picked = proxies.find((item) => item.id === e.target.value);
                if (picked) {
                  update({ proxy: picked });
                }
              }}
            >
              <option value="">Select saved proxy</option>
              {proxies.map((item) => (
                <option key={item.id ?? item.host} value={item.id ?? ""}>
                  {item.label || `${item.type}://${item.host}:${item.port}`}
                </option>
              ))}
            </Select>
          </div>

          <div className="pt-3 border-t border-line-subtle space-y-3">
            <h3 className="text-[13px] font-medium text-ink">Add or edit proxy</h3>
            <div className="grid grid-cols-[120px_1fr_92px] gap-2">
              <Select
                value={px.type || "http"}
                onChange={(e) => setProxyField({ type: e.target.value })}
              >
                <option value="http">HTTP Proxy</option>
                <option value="https">HTTPS Proxy</option>
                <option value="socks5">SOCKS5</option>
              </Select>
              <Input
                value={px.host}
                onChange={(e) => setProxyField({ host: e.target.value })}
                placeholder="IP Address or Host"
              />
              <Input
                value={String(px.port ?? "")}
                onChange={(e) => setProxyField({ port: e.target.value })}
                placeholder="Port"
              />
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <Input
                value={px.user ?? ""}
                onChange={(e) => setProxyField({ user: e.target.value })}
                placeholder="Proxy Username"
              />
              <Input
                type="password"
                value={px.pass ?? ""}
                onChange={(e) => setProxyField({ pass: e.target.value })}
                placeholder="Proxy Password"
              />
            </div>
            <Input
              value={px.rotateUrl ?? ""}
              onChange={(e) => setProxyField({ rotateUrl: e.target.value })}
              placeholder="Change IP URL (optional)"
            />
            <Button variant="accentOutline" loading={testing} onClick={() => void checkProxy()}>
              Check Proxy
            </Button>
          </div>
        </div>
      ) : (
        <p className="text-[13px] text-ink-2">This profile connects directly without a proxy.</p>
      )}
    </div>
  );
}

export function EditorTimezoneTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  const { catalogs, metadata } = useApp();
  const ipBased = new Set(draft.ipBased ?? []);
  const tzAuto = ipBased.has("timezone");
  const langAuto = ipBased.has("languages");

  const toggle = (key: string) => {
    const next = new Set(ipBased);
    if (next.has(key)) {
      next.delete(key);
    } else {
      next.add(key);
    }
    update({ ipBased: Array.from(next) });
  };

  const tzs =
    catalogs?.timezones && catalogs.timezones.length > 0
      ? catalogs.timezones
      : metadata.locales.map((l) => ({ id: l.timezone, offset: "" }));

  return (
    <div className="max-w-[460px] space-y-5">
      <div className="flex items-center gap-3">
        <Switch
          checked={tzAuto}
          onCheckedChange={() => toggle("timezone")}
          label="Fill timezone based on external IP"
        />
        <span className="text-[13px] text-ink">Fill timezone based on the external IP</span>
      </div>
      {!tzAuto ? (
        <Select value={draft.timezone} onChange={(e) => update({ timezone: e.target.value })}>
          {tzs.map((tz) => (
            <option key={tz.id} value={tz.id}>
              {tz.offset ? `[${tz.offset}] ${tz.id}` : tz.id}
            </option>
          ))}
        </Select>
      ) : null}

      <div className="pt-4 border-t border-line-subtle space-y-3">
        <div className="flex items-center gap-3">
          <Switch
            checked={langAuto}
            onCheckedChange={() => toggle("languages")}
            label="Fill language based on external IP"
          />
          <span className="text-[13px] text-ink">Fill language based on the external IP</span>
        </div>
        {!langAuto ? (
          <Select
            value={draft.locale}
            onChange={(e) => update(changeLocale(draft, e.target.value))}
          >
            {(
              catalogs?.languages ?? metadata.locales.map((l) => ({ code: l.code, label: l.code }))
            ).map((lang) => (
              <option key={lang.code} value={lang.code}>
                {lang.label} ({lang.code})
              </option>
            ))}
          </Select>
        ) : null}
      </div>
    </div>
  );
}

export function EditorExtensionsTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  return (
    <div className="max-w-[560px] space-y-2">
      <label className="text-[12px] text-ink-2" htmlFor="ed-ext">
        Extension folder paths (one per line)
      </label>
      <Textarea
        id="ed-ext"
        rows={8}
        value={draft.extensions ?? ""}
        onChange={(e) => update({ extensions: e.target.value })}
        placeholder="C:\Extensions\my-extension"
        className="font-mono text-[12px]"
      />
    </div>
  );
}

export function EditorBookmarksTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  return (
    <div className="max-w-[560px] space-y-2">
      <label className="text-[12px] text-ink-2" htmlFor="ed-bm">
        Edit Bookmarks (<code>Folder::Label::URL</code>)
      </label>
      <Textarea
        id="ed-bm"
        rows={10}
        value={draft.bookmarks ?? ""}
        onChange={(e) => update({ bookmarks: e.target.value })}
        placeholder="Work::Dashboard::https://example.org"
        className="font-mono text-[12px]"
      />
    </div>
  );
}

export function EditorGeolocationTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  const ipBased = new Set(draft.ipBased ?? []);
  const auto = ipBased.has("geolocation");

  const toggle = () => {
    const next = new Set(ipBased);
    if (next.has("geolocation")) {
      next.delete("geolocation");
    } else {
      next.add("geolocation");
    }
    update({ ipBased: Array.from(next) });
  };

  return (
    <div className="max-w-[460px] space-y-5">
      <Segmented
        value={(draft.geo || "Prompt") as "Prompt" | "Allow" | "Block"}
        options={[
          { value: "Prompt", label: "Prompt" },
          { value: "Allow", label: "Allow" },
          { value: "Block", label: "Block" },
        ]}
        onChange={(geo) => update({ geo })}
      />
      <div className="flex items-center gap-3">
        <Switch
          checked={auto}
          onCheckedChange={toggle}
          label="Fill geolocation based on external IP"
        />
        <span className="text-[13px] text-ink">Fill geolocation based on the external IP</span>
      </div>
      {!auto ? (
        <div className="grid grid-cols-3 gap-3">
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Latitude</label>
            <Input
              value={draft.geoLat ?? ""}
              onChange={(e) => update({ geoLat: e.target.value })}
              placeholder="40.7128"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Longitude</label>
            <Input
              value={draft.geoLon ?? ""}
              onChange={(e) => update({ geoLon: e.target.value })}
              placeholder="-74.0060"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Accuracy (m)</label>
            <Input
              type="number"
              value={draft.geoAccuracy ?? 100}
              onChange={(e) => update({ geoAccuracy: Number(e.target.value) || 100 })}
            />
          </div>
        </div>
      ) : null}
    </div>
  );
}

export function EditorCookiesTab({ draft }: { draft: ProfileRecord }) {
  const { notify } = useApp();
  const [raw, setRaw] = useState("");
  const [busy, setBusy] = useState(false);

  const onImport = async () => {
    if (draft._new) {
      notify("Save this profile before importing cookies.");
      return;
    }
    setBusy(true);
    try {
      const parsed = JSON.parse(raw) as JsonValue;
      await api.importProfileCookies(draft.id, { cookies: parsed, replace: false });
      setRaw("");
      notify("Cookies imported.");
    } catch (error) {
      notify(errorMessage(error, "Could not import cookies."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="max-w-[540px] space-y-4">
      <div className="flex items-center gap-2">
        <Button
          variant="accentOutline"
          loading={busy}
          disabled={!raw.trim()}
          onClick={() => void onImport()}
        >
          Import Cookies
        </Button>
      </div>
      <Textarea
        rows={9}
        value={raw}
        onChange={(e) => setRaw(e.target.value)}
        placeholder="Paste JSON cookie array here..."
        className="font-mono text-[12px]"
      />
    </div>
  );
}
