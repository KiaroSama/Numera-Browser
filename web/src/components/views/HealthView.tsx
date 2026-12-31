"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { RefreshCw, ShieldCheck } from "lucide-react";
import { api } from "@/api/endpoints";
import { Badge, Button } from "@/components/ui/primitives";
import type { CollisionsResponse } from "@/core/api-types";
import { auditProfile } from "@/core";
import { useApp } from "@/lib/store";
import { cn } from "@/lib/utils";

export function HealthView() {
  const { profiles, engineOnline, engineVersion, notify } = useApp();
  const [collisions, setCollisions] = useState<CollisionsResponse | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    setBusy(true);
    try {
      const col = await api.getProfileCollisions();
      setCollisions(col);
    } catch {
      setCollisions(null);
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    api
      .getProfileCollisions()
      .then((col) => {
        if (active) {
          setCollisions(col);
        }
      })
      .catch(() => {
        if (active) {
          setCollisions(null);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const audits = useMemo(
    () => profiles.map((p) => ({ profile: p, audit: auditProfile(p) })),
    [profiles],
  );
  const healthy = audits.filter((a) => a.audit.grade === "good").length;
  const warned = audits.filter((a) => a.audit.grade !== "good").length;

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[920px] space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-[20px] font-normal text-ink">Health</h1>
            <p className="mt-1 text-[13px] text-ink-2">
              Local engine status, fingerprint coherence, and collision checks.
            </p>
          </div>
          <Button variant="outline" size="sm" loading={busy} onClick={() => void load()}>
            <RefreshCw className="h-3.5 w-3.5" />
            Refresh
          </Button>
        </div>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <div className="rounded-[6px] border border-line bg-card p-3.5">
            <div className="text-[11px] uppercase tracking-wider text-ink-muted">Engine</div>
            <div className="mt-1 flex items-center gap-2 text-[15px] text-ink">
              <span className={cn("h-2 w-2 rounded-full", engineOnline ? "bg-ok" : "bg-danger")} />
              {engineOnline ? `v${engineVersion}` : "Offline"}
            </div>
          </div>
          <div className="rounded-[6px] border border-line bg-card p-3.5">
            <div className="text-[11px] uppercase tracking-wider text-ink-muted">Healthy</div>
            <div className="mt-1 text-[18px] text-ok tabular-nums">{healthy}</div>
          </div>
          <div className="rounded-[6px] border border-line bg-card p-3.5">
            <div className="text-[11px] uppercase tracking-wider text-ink-muted">Needs review</div>
            <div className="mt-1 text-[18px] text-warn tabular-nums">{warned}</div>
          </div>
          <div className="rounded-[6px] border border-line bg-card p-3.5">
            <div className="text-[11px] uppercase tracking-wider text-ink-muted">Collisions</div>
            <div className="mt-1 text-[18px] text-ink tabular-nums">
              {Array.isArray(collisions?.collisions) ? collisions.collisions.length : 0}
            </div>
          </div>
        </div>

        <section className="space-y-2">
          <h2 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
            Profile coherence ({audits.length})
          </h2>
          {audits.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-ink-muted">No profiles to audit.</p>
          ) : (
            <div className="divide-y divide-line-subtle">
              {audits.map(({ profile, audit }) => (
                <div
                  key={profile.id}
                  className="flex items-center justify-between py-2.5 text-[13px]"
                >
                  <div className="min-w-0">
                    <div className="text-ink truncate">{profile.name}</div>
                    {audit.findings[0] ? (
                      <div className="text-[12px] text-ink-muted truncate">
                        {audit.findings[0].message}
                      </div>
                    ) : (
                      <div className="text-[12px] text-ink-muted">No issues detected</div>
                    )}
                  </div>
                  <div className="flex items-center gap-2 shrink-0">
                    <Badge
                      tone={
                        audit.grade === "good" ? "ok" : audit.grade === "warn" ? "warn" : "danger"
                      }
                    >
                      {audit.score}%
                    </Badge>
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() =>
                        void api
                          .alignProfile(profile.id)
                          .then(() => notify(`Aligned "${profile.name}".`))
                          .catch((error: Error) => notify(error.message, true))
                      }
                    >
                      <ShieldCheck className="h-3.5 w-3.5" />
                      Align
                    </Button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
