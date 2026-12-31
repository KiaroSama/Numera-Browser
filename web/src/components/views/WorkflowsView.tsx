"use client";

import { useCallback, useEffect, useState } from "react";
import { Play, RefreshCw, Square, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Badge, Button } from "@/components/ui/primitives";
import type { WorkflowRecord, WorkflowRunRecord } from "@/core/api-types";
import { useApp } from "@/lib/store";

export function WorkflowsView() {
  const { notify } = useApp();
  const [workflows, setWorkflows] = useState<Array<WorkflowRecord>>([]);
  const [runs, setRuns] = useState<Array<WorkflowRunRecord>>([]);

  const load = useCallback(async (isActive: () => boolean = () => true) => {
    const [wf, rn] = await Promise.allSettled([api.listWorkflows(), api.listWorkflowRuns()]);
    if (!isActive()) {
      return;
    }
    if (wf.status === "fulfilled") {
      const val = wf.value;
      setWorkflows(Array.isArray(val) ? val : (val.workflows ?? []));
    }
    if (rn.status === "fulfilled") {
      const val = rn.value;
      setRuns(Array.isArray(val) ? val : (val.runs ?? []));
    }
  }, []);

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

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[920px] space-y-8">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-[20px] font-normal text-ink">Workflows</h1>
            <p className="mt-1 text-[13px] text-ink-2">
              Run saved workflows and manage execution history.
            </p>
          </div>
          <Button variant="outline" size="sm" onClick={() => void load()}>
            <RefreshCw className="h-3.5 w-3.5" />
            Refresh
          </Button>
        </div>

        <section className="space-y-2">
          <h2 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
            Saved workflows ({workflows.length})
          </h2>
          {workflows.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-ink-muted">No workflows saved yet.</p>
          ) : (
            <div className="divide-y divide-line-subtle">
              {workflows.map((wf) => {
                const id = String(wf.id ?? "");
                return (
                  <div key={id} className="flex items-center justify-between py-3 text-[13px]">
                    <div>
                      <div className="text-ink">{String(wf.name ?? id)}</div>
                      <div className="text-[12px] text-ink-muted font-mono">{id}</div>
                    </div>
                    <div className="flex items-center gap-1.5">
                      <Button
                        variant="accentOutline"
                        size="sm"
                        onClick={() =>
                          void api
                            .runWorkflow(id)
                            .then(() => {
                              void load();
                              notify("Workflow started.");
                            })
                            .catch((error: Error) => notify(error.message, true))
                        }
                      >
                        <Play className="h-3 w-3" />
                        Run
                      </Button>
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() =>
                          void api
                            .deleteWorkflow(id)
                            .then(() => {
                              void load();
                              notify("Workflow deleted.");
                            })
                            .catch((error: Error) => notify(error.message, true))
                        }
                      >
                        <Trash2 className="h-3.5 w-3.5 text-danger" />
                      </Button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>

        <section className="space-y-2">
          <h2 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
            Recent runs ({runs.length})
          </h2>
          {runs.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-ink-muted">No runs recorded yet.</p>
          ) : (
            <div className="divide-y divide-line-subtle">
              {runs.map((run) => {
                const rid = String(run.run_id ?? run.id ?? "");
                const status = String(run.status ?? "unknown");
                return (
                  <div key={rid} className="flex items-center justify-between py-3 text-[13px]">
                    <div className="flex items-center gap-3">
                      <span className="font-mono text-[12px] text-ink">{rid}</span>
                      <Badge
                        tone={
                          status === "completed" || status === "ok"
                            ? "ok"
                            : status === "failed"
                              ? "danger"
                              : "neutral"
                        }
                      >
                        {status}
                      </Badge>
                    </div>
                    {status === "running" ? (
                      <Button
                        variant="danger"
                        size="sm"
                        onClick={() =>
                          void api
                            .cancelWorkflowRun(rid)
                            .then(() => {
                              void load();
                              notify("Run canceled.");
                            })
                            .catch((error: Error) => notify(error.message, true))
                        }
                      >
                        <Square className="h-3 w-3" />
                        Cancel
                      </Button>
                    ) : null}
                  </div>
                );
              })}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
