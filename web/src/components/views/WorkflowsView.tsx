"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Play, RefreshCw, Trash2 } from "lucide-react";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { Button, Select } from "@/components/ui/primitives";
import { WorkflowRunItem } from "@/components/views/WorkflowRunItem";
import type {
  JsonValue,
  OwnedPageRecord,
  WorkflowRecord,
  WorkflowResultsResponse,
  WorkflowRunRecord,
} from "@/core/api-types";
import { useNativeInputSync, workflowPageKey } from "@/lib/native-input";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

const EXPIRED_MESSAGE =
  "The retained result expired. Run the workflow again to export new results.";

function isExpiredError(err: unknown): boolean {
  return err instanceof ApiError && (err.status === 410 || err.kind === "result_expired");
}

function triggerDownload(filename: string, content: string, format: "json" | "csv"): void {
  const mime = format === "csv" ? "text/csv" : "application/json";
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  window.setTimeout(() => {
    URL.revokeObjectURL(url);
  }, 1000);
}

function WorkflowPagePicker({
  fieldKey,
  profileId,
  profileLabel,
  pages,
  value,
  statusText,
  loading,
  onChange,
  onRefresh,
}: {
  fieldKey: string;
  profileId: string;
  profileLabel: string;
  pages: Array<OwnedPageRecord>;
  value: string;
  statusText: string;
  loading: boolean;
  onChange: (next: string) => void;
  onRefresh: () => void;
}) {
  const selectRef = useRef<HTMLSelectElement>(null);
  useNativeInputSync(selectRef, "change", onChange);

  return (
    <div className="flex flex-wrap items-center gap-2">
      <Select
        ref={selectRef}
        data-field={fieldKey}
        aria-label={`Page for ${profileLabel}`}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="max-w-[320px]"
      >
        <option value="">Auto (only when one eligible page matches)</option>
        {pages.map((p) => (
          <option key={p.page_ref} value={p.page_ref}>
            {p.title ? `${p.origin} · ${p.title}` : p.origin}
          </option>
        ))}
      </Select>
      <Button
        variant="outline"
        size="sm"
        data-action="parity-pages"
        data-id={profileId}
        disabled={loading}
        onClick={onRefresh}
      >
        <RefreshCw className="h-3.5 w-3.5" />
        Refresh pages
      </Button>
      {statusText ? (
        <span role="status" className="text-[12px] text-ink-muted">
          {statusText}
        </span>
      ) : null}
    </div>
  );
}

export function WorkflowsView() {
  const { notify, profiles, refreshProfiles } = useApp();
  const [workflows, setWorkflows] = useState<Array<WorkflowRecord>>([]);
  const [runs, setRuns] = useState<Array<WorkflowRunRecord>>([]);
  const [pagesByProfile, setPagesByProfile] = useState<Record<string, Array<OwnedPageRecord>>>({});
  const [pageStatus, setPageStatus] = useState<Record<string, string>>({});
  const [loadingPagesId, setLoadingPagesId] = useState<string | null>(null);
  const [selectedPages, setSelectedPages] = useState<Record<string, string>>({});
  const [resultsByRun, setResultsByRun] = useState<Record<string, WorkflowResultsResponse>>({});
  const [resultErrors, setResultErrors] = useState<Record<string, string>>({});
  const [busyRunId, setBusyRunId] = useState<string | null>(null);
  const [busyExportId, setBusyExportId] = useState<string | null>(null);

  const load = useCallback(
    async (isActive: () => boolean = () => true) => {
      const [wf, rn] = await Promise.allSettled([
        api.listWorkflows(),
        api.listWorkflowRuns(),
        refreshProfiles(),
      ]);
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

  const loadPages = async (profId: string) => {
    setLoadingPagesId(profId);
    setPageStatus((prev) => ({ ...prev, [profId]: "" }));
    try {
      const res = await api.listProfilePages(profId);
      const list = Array.isArray(res.pages) ? res.pages : [];
      setPagesByProfile((prev) => ({ ...prev, [profId]: list }));
      setPageStatus((prev) => ({
        ...prev,
        [profId]: list.length === 0 ? "No eligible pages found." : "",
      }));
    } catch (error) {
      setPageStatus((prev) => ({
        ...prev,
        [profId]: errorMessage(error, "Could not load open pages."),
      }));
    } finally {
      setLoadingPagesId(null);
    }
  };

  const handleRun = async (wf: WorkflowRecord) => {
    const id = String(wf.id ?? "");
    const body: Record<string, JsonValue> = {
      background: wf.mode === "extract",
    };
    if (wf.mode === "extract" && Array.isArray(wf.profile_ids)) {
      const bindings: Record<string, string> = {};
      for (const profId of wf.profile_ids) {
        const key = workflowPageKey(id, profId);
        if (!key) {
          continue;
        }
        const domEl = document.querySelector<HTMLSelectElement>(`select[data-field="${key}"]`);
        const page = domEl ? domEl.value : (selectedPages[key] ?? "");
        if (page) {
          bindings[profId] = page;
        }
      }
      if (Object.keys(bindings).length > 0) {
        body.page_bindings = bindings;
      }
    }
    setBusyRunId(id);
    try {
      await api.runWorkflow(id, body);
      await load();
      notify("Workflow started.");
    } catch (error) {
      notify(errorMessage(error, "Could not start workflow."), true);
    } finally {
      setBusyRunId(null);
    }
  };

  const handleLoadResults = async (runId: string) => {
    setResultErrors((prev) => {
      const next = { ...prev };
      delete next[runId];
      return next;
    });
    try {
      const res = await api.getWorkflowRunResults(runId);
      setResultsByRun((prev) => ({ ...prev, [runId]: res }));
    } catch (error) {
      const msg = isExpiredError(error)
        ? EXPIRED_MESSAGE
        : errorMessage(error, "Could not load workflow results.");
      setResultErrors((prev) => ({ ...prev, [runId]: msg }));
      notify(msg, true);
    }
  };

  const handleExport = async (runId: string, format: "json" | "csv") => {
    setBusyExportId(runId);
    try {
      const res = await api.exportWorkflowRun(runId, { format });
      if (typeof res.content !== "string") {
        throw new Error("The engine returned an invalid workflow export.");
      }
      const safeId = runId.replaceAll(/[^A-Za-z0-9_-]/g, "_");
      triggerDownload(`workflow-${safeId}-results.${format}`, res.content, format);
      notify("Workflow results downloaded.");
    } catch (error) {
      const msg = isExpiredError(error)
        ? EXPIRED_MESSAGE
        : errorMessage(error, "Could not export workflow results.");
      if (isExpiredError(error)) {
        setResultErrors((prev) => ({ ...prev, [runId]: EXPIRED_MESSAGE }));
      }
      notify(msg, true);
    } finally {
      setBusyExportId(null);
    }
  };

  const handleCancel = (runId: string) => {
    void api
      .cancelWorkflowRun(runId)
      .then(() => {
        void load();
        notify("Run canceled.");
      })
      .catch((error: Error) => notify(error.message, true));
  };

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[960px] space-y-8">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-[20px] font-normal text-ink">Workflows</h1>
            <p className="mt-1 text-[13px] text-ink-2">
              Run saved workflows and manage execution history.
            </p>
          </div>
          <Button
            variant="outline"
            size="sm"
            data-action="workflow-refresh"
            onClick={() => void load()}
          >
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
            <ul className="divide-y divide-line-subtle">
              {workflows.map((wf) => {
                const id = String(wf.id ?? "");
                const background = wf.mode !== "extract" || wf.retain_results === true;
                const wfProfiles = Array.isArray(wf.profile_ids) ? wf.profile_ids : [];
                return (
                  <li key={id} className="py-3 space-y-2 text-[13px]">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-ink">{String(wf.name ?? id)}</div>
                        <div className="text-[12px] text-ink-muted font-mono">{id}</div>
                      </div>
                      <div className="flex items-center gap-1.5">
                        <Button
                          variant="accentOutline"
                          size="sm"
                          data-action="workflow-run"
                          data-id={id}
                          disabled={busyRunId === id || !background}
                          onClick={() => void handleRun(wf)}
                        >
                          <Play className="h-3 w-3" />
                          Run
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          aria-label={`Delete ${wf.name ?? id}`}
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
                    {background && wf.mode === "extract" && wfProfiles.length > 0 ? (
                      <div className="space-y-1.5">
                        {wfProfiles.map((profId) => {
                          const key = workflowPageKey(id, profId);
                          if (!key) {
                            return null;
                          }
                          const label = profiles.find((p) => p.id === profId)?.name || profId;
                          return (
                            <WorkflowPagePicker
                              key={key}
                              fieldKey={key}
                              profileId={profId}
                              profileLabel={label}
                              pages={pagesByProfile[profId] ?? []}
                              value={selectedPages[key] ?? ""}
                              statusText={pageStatus[profId] ?? ""}
                              loading={loadingPagesId === profId}
                              onChange={(val) =>
                                setSelectedPages((prev) => ({ ...prev, [key]: val }))
                              }
                              onRefresh={() => void loadPages(profId)}
                            />
                          );
                        })}
                      </div>
                    ) : null}
                    {!background ? (
                      <p className="text-[12px] text-ink-muted">
                        This workflow does not retain results. Save a revision with result retention
                        to run it here.
                      </p>
                    ) : null}
                  </li>
                );
              })}
            </ul>
          )}
        </section>

        <section className="space-y-2">
          <h2 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
            Recent runs ({runs.length})
          </h2>
          {runs.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-ink-muted">No runs recorded yet.</p>
          ) : (
            <ul className="divide-y divide-line-subtle">
              {runs.map((run) => {
                const rid = String(run.run_id ?? run.id ?? "");
                return (
                  <WorkflowRunItem
                    key={rid}
                    run={run}
                    result={resultsByRun[rid]}
                    resultError={resultErrors[rid]}
                    busyExport={busyExportId === rid}
                    onCancel={handleCancel}
                    onLoadResults={(id) => void handleLoadResults(id)}
                    onExport={(id, fmt) => void handleExport(id, fmt)}
                  />
                );
              })}
            </ul>
          )}
        </section>
      </div>
    </div>
  );
}
