"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { Play, RefreshCw, Wrench } from "lucide-react";
import { api } from "@/api/endpoints";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ScraplingExtractPanel } from "@/components/engines/ScraplingExtractPanel";
import { Badge, Button, Textarea } from "@/components/ui/primitives";
import type { EnginesMap, JsonValue, ScraplingStatusResponse } from "@/core/api-types";
import type { ScraplingToolInfo } from "@/core/types";
import { useApp } from "@/lib/store";
import { cn, errorMessage } from "@/lib/utils";

/** Clean 2-column Engines status + full 17-tool Scrapling workbench. */
export function EnginesScraplingView() {
  const { notify, refreshProfiles } = useApp();
  const [engines, setEngines] = useState<EnginesMap | null>(null);
  const [scrapling, setScrapling] = useState<ScraplingStatusResponse | null>(null);
  const [tools, setTools] = useState<Array<ScraplingToolInfo>>([]);
  const [activeTool, setActiveTool] = useState<ScraplingToolInfo | null>(null);
  const [argsJson, setArgsJson] = useState("{}");
  const [result, setResult] = useState<string>("");
  const [running, setRunning] = useState(false);

  const load = useCallback(
    async (isActive: () => boolean = () => true) => {
      const [eng, sc, tl] = await Promise.allSettled([
        api.getEngines(),
        api.getScraplingStatus(),
        api.listScraplingTools(),
        refreshProfiles(),
      ]);
      if (!isActive()) {
        return;
      }
      if (eng.status === "fulfilled") {
        const val = eng.value;
        setEngines(
          (val.engines && typeof val.engines === "object" ? val.engines : val) as EnginesMap,
        );
      }
      if (sc.status === "fulfilled") {
        setScrapling(sc.value);
      }
      if (tl.status === "fulfilled") {
        const val = tl.value;
        const list = Array.isArray(val) ? val : (val.tools ?? []);
        setTools(list);
        setActiveTool((prev) => prev ?? list[0] ?? null);
      }
    },
    [refreshProfiles],
  );

  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      if (active) {
        void load(() => active);
      }
    }, 0);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [load]);

  const runTool = async () => {
    if (!activeTool) {
      return;
    }
    setRunning(true);
    setResult("");
    try {
      const parsed = JSON.parse(argsJson || "{}") as JsonValue;
      const res = await api.runScraplingTool(activeTool.name, parsed);
      setResult(JSON.stringify(res, null, 2));
      notify(`Ran ${activeTool.name}.`);
    } catch (error) {
      const msg = errorMessage(error, "Tool execution failed.");
      setResult(`Error: ${msg}`);
      notify(msg, true);
    } finally {
      setRunning(false);
    }
  };

  const checkUpdates = async () => {
    try {
      await api.checkScraplingUpdates();
      await load();
      notify("Scrapling update check complete.");
    } catch (error) {
      notify(errorMessage(error, "Could not check Scrapling updates."), true);
    }
  };

  const engineEntries = useMemo(() => {
    if (!engines) {
      return [];
    }
    return Object.entries(engines).filter(([, v]) => Boolean(v && typeof v === "object"));
  }, [engines]);

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6 space-y-8">
      <div className="max-w-[1160px] space-y-8">
        {/* Engines Grid */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-[20px] font-normal text-ink">Engines &amp; Scrapling</h1>
              <p className="mt-0.5 text-[13px] text-ink-2">
                Browser engines and all {tools.length || 17} Scrapling runtime tools.
              </p>
            </div>
            <Button variant="outline" size="sm" onClick={() => void load()}>
              <RefreshCw className="h-3.5 w-3.5" />
              Refresh
            </Button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-3">
            {engineEntries.length === 0
              ? ["CloakBrowser", "Camoufox", "Patchright", "Playwright"].map((name) => (
                  <div key={name} className="rounded-[6px] border border-line bg-card p-3.5">
                    <div className="text-[14px] text-ink">{name}</div>
                    <div className="mt-1 text-[12px] text-ink-muted">Status pending</div>
                  </div>
                ))
              : engineEntries.map(([id, info]) => {
                  const obj = info ?? {};
                  const ok = Boolean(obj.installed ?? obj.available ?? obj.ready);
                  return (
                    <div
                      key={id}
                      className="rounded-[6px] border border-line bg-card p-3.5 space-y-1.5"
                    >
                      <div className="flex items-center justify-between">
                        <span className="text-[14px] text-ink capitalize">{id}</span>
                        <Badge tone={ok ? "ok" : "neutral"}>{ok ? "Ready" : "Missing"}</Badge>
                      </div>
                      <div className="text-[12px] text-ink-muted truncate">
                        {typeof obj.version === "string" ? `v${obj.version}` : "Local runtime"}
                      </div>
                    </div>
                  );
                })}
          </div>
        </section>

        {/* Scrapling Runtime Summary */}
        <CloakAcquisition />

        <section className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3 pb-2 border-b border-line-subtle">
            <div className="flex items-center gap-3">
              <h2 className="text-[15px] font-medium text-ink">Scrapling Runtime</h2>
              <Badge tone={scrapling?.ready || scrapling?.installed ? "ok" : "warn"}>
                {String(scrapling?.health ?? scrapling?.state ?? "unknown")}
              </Badge>
            </div>
            <div className="flex items-center gap-2">
              <Button variant="outline" size="sm" onClick={() => void checkUpdates()}>
                <RefreshCw className="h-3.5 w-3.5" />
                Check updates
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={() =>
                  void api
                    .applyScraplingUpdates({})
                    .then(() => {
                      void load();
                      notify("Scrapling update applied.");
                    })
                    .catch((error: Error) => notify(error.message, true))
                }
              >
                <Wrench className="h-3.5 w-3.5" />
                Apply / Repair
              </Button>
            </div>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-[12px]">
            {[
              ["Installed", scrapling?.installed_version ?? scrapling?.installed ?? "—"],
              ["Active", scrapling?.active_version ?? "—"],
              [
                "Latest upstream",
                scrapling?.latest_upstream_version ?? scrapling?.latest_upstream ?? "—",
              ],
              ["Tools available", tools.length],
            ].map(([label, val]) => (
              <div
                key={String(label)}
                className="rounded-[4px] border border-line-subtle bg-card/60 px-3 py-2"
              >
                <div className="text-ink-muted">{String(label)}</div>
                <div className="mt-0.5 text-[13px] text-ink tabular-nums">{String(val)}</div>
              </div>
            ))}
          </div>
        </section>

        <ScraplingExtractPanel scrapling={scrapling} />

        {/* All 17 Scrapling Tools Workbench */}
        <section className="grid grid-cols-1 lg:grid-cols-[280px_1fr] gap-5 min-h-[380px]">
          <div className="rounded-[6px] border border-line bg-card p-2 overflow-y-auto max-h-[520px] space-y-0.5">
            {tools.length === 0 ? (
              <p className="p-3 text-[12px] text-ink-muted">
                No Scrapling tools returned by the engine yet.
              </p>
            ) : (
              tools.map((tool) => {
                const active = activeTool?.name === tool.name;
                return (
                  <button
                    key={tool.name}
                    type="button"
                    onClick={() => {
                      setActiveTool(tool);
                      setArgsJson(tool.defaultArgs || "{}");
                      setResult("");
                    }}
                    className={cn(
                      "w-full text-left rounded-[4px] px-2.5 py-2 text-[13px] cursor-pointer transition-colors",
                      active ? "bg-accent-dim text-accent-text" : "text-ink-row hover:bg-hover",
                    )}
                  >
                    <div className="font-mono text-[12px] truncate">{tool.name}</div>
                    {tool.group ? (
                      <div className="text-[11px] text-ink-muted">{tool.group}</div>
                    ) : null}
                  </button>
                );
              })
            )}
          </div>

          <div className="rounded-[6px] border border-line bg-card p-4 flex flex-col gap-3">
            {activeTool ? (
              <>
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <h3 className="text-[15px] font-mono text-ink">{activeTool.name}</h3>
                    <p className="mt-1 text-[13px] text-ink-2">
                      {activeTool.description || "Run this Scrapling tool via the local engine."}
                    </p>
                  </div>
                  <Button
                    variant="primary"
                    size="sm"
                    loading={running}
                    onClick={() => void runTool()}
                  >
                    <Play className="h-3.5 w-3.5" />
                    Run tool
                  </Button>
                </div>
                <div className="space-y-1">
                  <label className="text-[12px] text-ink-2">Arguments (JSON)</label>
                  <Textarea
                    rows={5}
                    value={argsJson}
                    onChange={(e) => setArgsJson(e.target.value)}
                    className="font-mono text-[12px]"
                  />
                </div>
                <div className="space-y-1 flex-1 min-h-0 flex flex-col">
                  <label className="text-[12px] text-ink-2">Output</label>
                  <pre className="flex-1 min-h-[160px] max-h-[280px] overflow-auto rounded-[4px] border border-line-subtle bg-panel p-3 font-mono text-[12px] text-ink-row whitespace-pre-wrap">
                    {result || "Output will appear here after running the tool."}
                  </pre>
                </div>
              </>
            ) : (
              <div className="py-12 text-center text-[13px] text-ink-muted">
                Select a Scrapling tool from the list.
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
