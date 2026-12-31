"use client";

import { auditProfile } from "@/core";
import type { ProfileRecord } from "@/core/types";
import { cn } from "@/lib/utils";

/** GoLogin-exact right-hand flat Profile Summary card inside ProfileEditor. */
export function ProfileSummary({ draft }: { draft: ProfileRecord }) {
  const audit = auditProfile(draft);
  const ipBased = new Set(draft.ipBased ?? []);
  const fontsCount = draft.fontList
    ? draft.fontList
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean).length
    : 149;

  const rows: Array<[string, string]> = [
    ["Profile Name", draft.name || "—"],
    ["Proxy", draft.proxy?.host ? `${draft.proxy.type || "http"}://${draft.proxy.host}` : "none"],
    ["Browser", draft.browser || "chrome"],
    ["OS", draft.os || "Windows"],
    ["User-Agent", draft.userAgent ? `${draft.userAgent.slice(0, 26)}…` : "—"],
    ["Resolution", draft.screen || "1920x1080"],
    ["Languages", ipBased.has("languages") ? "based on ip" : draft.locale || "en-US"],
    ["Timezone", ipBased.has("timezone") ? "based on ip" : draft.timezone || "Auto"],
    ["Geolocation", draft.geo || "prompt"],
    ["WebRTC", draft.webrtc || "altered"],
    ["Canvas", draft.canvas || "noise"],
    ["Client Rects", draft.clientRects || "off"],
    ["WebGL Image", draft.webglImage || "off"],
    ["Audio Context", draft.audio || "noise"],
    ["Fonts", String(fontsCount)],
    [
      "Media devices",
      `(${draft.mediaVideo ?? 1}|${draft.mediaAudio ?? 1}|${draft.mediaSpeakers ?? 1})`,
    ],
    ["DNT", draft.dnt ? "true" : "false"],
    ["Coherence", `${audit.score}%`],
  ];

  return (
    <aside aria-label="Profile Summary" className="w-[248px] shrink-0 hidden lg:block">
      <h2 className="text-[13px] font-medium text-ink mb-3">Profile Summary</h2>
      <div className="rounded-[4px] border border-line-subtle bg-card p-3.5 space-y-1.5 text-[12px]">
        {rows.map(([label, value]) => (
          <div key={label} className="flex items-baseline justify-between gap-2 leading-[18px]">
            <span className="text-ink-2 shrink-0">{label}:</span>
            <span
              className={cn(
                "text-right truncate",
                label === "Coherence"
                  ? audit.grade === "good"
                    ? "text-ok tabular-nums"
                    : audit.grade === "warn"
                      ? "text-warn tabular-nums"
                      : "text-danger tabular-nums"
                  : "text-ink",
              )}
            >
              {value}
            </span>
          </div>
        ))}
      </div>
    </aside>
  );
}
