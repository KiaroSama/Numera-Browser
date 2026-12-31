"use client";

import { useState } from "react";
import { Activity, Copy, Plug, ShieldCheck, Square } from "lucide-react";
import { api } from "@/api/endpoints";
import { Badge, Button, Switch } from "@/components/ui/primitives";
import type { ProfileRecord } from "@/core/types";
import { useApp } from "@/lib/store";
import { copyToClipboard, errorMessage } from "@/lib/utils";

/**
 * Old-UI action parity panel inside ProfileEditor:
 * IP check, Trust / Align / TLS / DNS probes, Warm-up now,
 * Cookie JSON/Netscape export, and CDP attach/detach with snippet copy.
 */
export function EditorProbesPanel({ draft }: { draft: ProfileRecord }) {
  const { notify } = useApp();
  const [busy, setBusy] = useState(false);
  const [headless, setHeadless] = useState(false);
  const [cdpPort, setCdpPort] = useState<number | null>(null);
  const [probeOutput, setProbeOutput] = useState<string>("");

  const runProbe = async (
    label: string,
    fn: () => Promise<object | string | number | boolean | null>,
  ) => {
    if (draft._new) {
      notify("Save this profile first.");
      return;
    }
    setBusy(true);
    try {
      const res = await fn();
      setProbeOutput(JSON.stringify(res, null, 2));
      notify(`${label} complete.`);
    } catch (error) {
      const msg = errorMessage(error, `${label} failed.`);
      setProbeOutput(`Error: ${msg}`);
      notify(msg, true);
    } finally {
      setBusy(false);
    }
  };

  const exportCookies = async (format: "json" | "netscape") => {
    if (draft._new) {
      notify("Save this profile before exporting cookies.");
      return;
    }
    try {
      const res = await api.exportProfileCookies(draft.id, format);
      const ext = format === "json" ? "json" : "txt";
      const mime = format === "json" ? "application/json" : "text/plain";
      const blob = new Blob([res.content], { type: mime });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${draft.name.replaceAll(/[^a-z0-9-_]+/gi, "-")}-cookies.${ext}`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      notify(`Exported ${res.count} cookies.`);
    } catch (error) {
      notify(errorMessage(error, "Couldn't export cookies."), true);
    }
  };

  const attach = async () => {
    if (draft._new) {
      notify("Save this profile before attaching CDP.");
      return;
    }
    setBusy(true);
    try {
      const res = await api.attachProfile(draft.id, headless);
      const port = typeof res.port === "number" ? res.port : null;
      setCdpPort(port);
      notify(port ? `Attached on :${port}.` : "CDP session attached.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't attach CDP."), true);
    } finally {
      setBusy(false);
    }
  };

  const detach = async () => {
    try {
      await api.stopProfile(draft.id);
      setCdpPort(null);
      notify("CDP session detached.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't detach CDP."), true);
    }
  };

  const snippet = cdpPort
    ? `const browser = await chromium.connectOverCDP("http://127.0.0.1:${cdpPort}");`
    : "";

  return (
    <div className="space-y-5 pt-4 border-t border-line-subtle max-w-[580px]">
      <div className="space-y-2">
        <h3 className="text-[13px] font-medium text-ink">Diagnostics &amp; warm-up</h3>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => void runProbe("IP check", () => api.checkProfileIp(draft.id))}
          >
            <Activity className="h-3.5 w-3.5" />
            Check IP
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => void runProbe("Trust check", () => api.trustProfile(draft.id))}
          >
            <ShieldCheck className="h-3.5 w-3.5" />
            Trust
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => void runProbe("Auto-adjust", () => api.alignProfile(draft.id))}
          >
            Align
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => void runProbe("TLS probe", () => api.probeTls(draft.id))}
          >
            TLS
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => void runProbe("DNS probe", () => api.probeDns(draft.id))}
          >
            DNS
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() =>
              void runProbe("Warm-up", () => api.warmupProfile(draft.id, 5, "default"))
            }
          >
            Warm now
          </Button>
        </div>
      </div>

      <div className="space-y-2">
        <h3 className="text-[13px] font-medium text-ink">Cookie export</h3>
        <div className="flex gap-2">
          <Button variant="outline" size="sm" onClick={() => void exportCookies("json")}>
            Export JSON
          </Button>
          <Button variant="outline" size="sm" onClick={() => void exportCookies("netscape")}>
            Export Netscape
          </Button>
        </div>
      </div>

      <div className="space-y-2">
        <div className="flex items-center gap-3">
          <h3 className="text-[13px] font-medium text-ink">CDP attach</h3>
          {cdpPort ? <Badge tone="ok">:{cdpPort}</Badge> : null}
        </div>
        <div className="flex flex-wrap items-center gap-3">
          <div className="flex items-center gap-2 text-[12px] text-ink-2">
            <Switch checked={headless} onCheckedChange={setHeadless} label="Headless mode" />
            <span>Headless</span>
          </div>
          {cdpPort ? (
            <Button variant="danger" size="sm" onClick={() => void detach()}>
              <Square className="h-3 w-3" />
              Detach
            </Button>
          ) : (
            <Button variant="accentOutline" size="sm" loading={busy} onClick={() => void attach()}>
              <Plug className="h-3.5 w-3.5" />
              Attach CDP
            </Button>
          )}
        </div>
        {snippet ? (
          <div className="flex items-center gap-2">
            <code className="flex-1 truncate rounded-[4px] border border-line bg-card px-2.5 py-1.5 font-mono text-[11px] text-ink-row">
              {snippet}
            </code>
            <Button
              variant="ghost"
              size="sm"
              onClick={() =>
                void copyToClipboard(snippet).then((ok) =>
                  notify(ok ? "Snippet copied." : "Copy failed.", !ok),
                )
              }
            >
              <Copy className="h-3.5 w-3.5" />
              Copy
            </Button>
          </div>
        ) : null}
      </div>

      {probeOutput ? (
        <pre className="rounded-[4px] border border-line-subtle bg-card p-3 font-mono text-[11px] text-ink-row overflow-auto max-h-[180px]">
          {probeOutput}
        </pre>
      ) : null}
    </div>
  );
}
