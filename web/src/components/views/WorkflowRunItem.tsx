"use client";

import { Download, Eye, Square } from "lucide-react";
import { Badge, Button } from "@/components/ui/primitives";
import type {
  WorkflowProfileResult,
  WorkflowResultsResponse,
  WorkflowRunRecord,
  WorkflowStepResult,
} from "@/core/api-types";

function isProfileResult(
  item: WorkflowStepResult | WorkflowProfileResult,
): item is WorkflowProfileResult {
  return "profile_id" in item;
}

function outcomeTone(value: string): "ok" | "danger" | "neutral" {
  if (value === "completed" || value === "succeeded" || value === "ok") {
    return "ok";
  }
  if (value === "failed" || value === "cancelled") {
    return "danger";
  }
  return "neutral";
}

function ProfileStepsDetails({
  items,
}: {
  items: Array<WorkflowProfileResult | WorkflowStepResult>;
}) {
  if (items.length === 0) {
    return null;
  }
  return (
    <details className="rounded-[4px] border border-line-subtle bg-panel/60 px-3 py-2 text-[12px]">
      <summary className="cursor-pointer text-ink-2 hover:text-ink">
        Profile and step results
      </summary>
      <ul className="mt-2 space-y-2">
        {items.slice(0, 16).map((entry, idx) => {
          if (isProfileResult(entry)) {
            const profId = entry.profile_id ?? `profile-${idx}`;
            return (
              <li key={profId} className="space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <strong className="font-mono text-ink">{profId}</strong>
                  <span className="text-ink-2">{entry.outcome ?? "unknown"}</span>
                  {entry.failure_code ? (
                    <span className="text-danger">
                      Failure: <code>{entry.failure_code}</code>
                    </span>
                  ) : null}
                </div>
                {Array.isArray(entry.steps) && entry.steps.length > 0 ? (
                  <ul className="pl-4 space-y-0.5 text-ink-2">
                    {entry.steps.slice(0, 16).map((st, sIdx) => (
                      <li key={st.step ?? sIdx}>
                        Step {st.step ?? sIdx + 1}: {st.outcome ?? st.status ?? "unknown"} (
                        {st.matches ?? 0} matches{st.truncated ? "; truncated" : ""})
                        {st.failure_code ? (
                          <span className="ml-2 text-danger">
                            Failure: <code>{st.failure_code}</code>
                          </span>
                        ) : null}
                      </li>
                    ))}
                  </ul>
                ) : null}
              </li>
            );
          }
          return (
            <li key={entry.step ?? idx} className="text-ink-2">
              Step {entry.step ?? idx + 1}: {entry.outcome ?? entry.status ?? "unknown"} (
              {entry.matches ?? 0} matches{entry.truncated ? "; truncated" : ""})
              {entry.failure_code ? (
                <span className="ml-2 text-danger">
                  Failure: <code>{entry.failure_code}</code>
                </span>
              ) : null}
            </li>
          );
        })}
      </ul>
    </details>
  );
}

export function WorkflowRunItem({
  run,
  result,
  resultError,
  busyExport,
  onCancel,
  onLoadResults,
  onExport,
}: {
  run: WorkflowRunRecord;
  result: WorkflowResultsResponse | undefined;
  resultError: string | undefined;
  busyExport: boolean;
  onCancel: (runId: string) => void;
  onLoadResults: (runId: string) => void;
  onExport: (runId: string, format: "json" | "csv") => void;
}) {
  const runId = String(run.run_id ?? run.id ?? "");
  const status = String(run.outcome ?? run.status ?? "unknown");
  const rawStatus = String(run.status ?? "");
  const isActive =
    (rawStatus === "queued" || rawStatus === "running") && !run.outcome && !run.cancelled;

  const canPreview =
    Boolean(runId) &&
    rawStatus !== "queued" &&
    rawStatus !== "running" &&
    (typeof run.result_ref === "string" ||
      typeof run.result_expires_at === "number" ||
      (run.retain_results === true &&
        (rawStatus === "completed" || typeof run.outcome === "string")));

  const artifacts = Array.isArray(result?.artifacts) ? result.artifacts : [];
  const profileResults = Array.isArray(run.per_profile_results) ? run.per_profile_results : [];

  return (
    <li className="py-3 space-y-2 text-[13px]">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2.5">
          {run.workflow_id ? <strong className="text-ink">{run.workflow_id}</strong> : null}
          <code className="font-mono text-[12px] text-ink-2">{runId}</code>
          <Badge tone={outcomeTone(status)}>{status}</Badge>
          {run.failure_code ? (
            <span className="text-[12px] text-danger">
              Failure: <code>{run.failure_code}</code>
            </span>
          ) : null}
          {run.cancelled && !run.outcome ? (
            <span role="status" className="text-[12px] text-ink-muted">
              Cancellation requested; waiting for settlement.
            </span>
          ) : null}
        </div>
        <div className="flex items-center gap-1.5">
          {isActive ? (
            <Button variant="danger" size="sm" onClick={() => onCancel(runId)}>
              <Square className="h-3 w-3" />
              Cancel
            </Button>
          ) : null}
          {canPreview ? (
            <Button
              variant="outline"
              size="sm"
              data-action="workflow-results"
              data-id={runId}
              onClick={() => onLoadResults(runId)}
            >
              <Eye className="h-3.5 w-3.5" />
              {result ? "Refresh results" : "View results"}
            </Button>
          ) : null}
        </div>
      </div>

      {profileResults.length > 0 ? <ProfileStepsDetails items={profileResults} /> : null}

      {resultError ? (
        <p role="alert" className="text-[12px] text-danger">
          {resultError}
        </p>
      ) : null}

      {result ? (
        <section
          className="ps-workflow-artifacts rounded-[4px] border border-line bg-panel p-3 space-y-2"
          aria-label="Retained workflow result"
        >
          <dl className="flex flex-wrap gap-x-5 gap-y-1 text-[12px]">
            <div>
              <dt className="inline text-ink-muted">Workflow revision: </dt>
              <dd className="inline font-mono text-ink">{result.workflow_revision ?? "—"}</dd>
            </div>
            {artifacts.slice(0, 16).map((artifact, idx) => {
              const source = artifact.result ?? artifact;
              const page = source.page_ref ?? artifact.page_ref ?? "—";
              const runtime = source.runtime_version ?? artifact.runtime_version ?? "—";
              const gen = source.runtime_generation ?? artifact.runtime_generation ?? "—";
              const failCode = source.failure_code ?? artifact.failure_code;
              return (
                <div key={`${page}-${idx}`} className="flex flex-wrap gap-x-4 gap-y-1">
                  <span>
                    <span className="text-ink-muted">Page: </span>
                    <span className="font-mono text-ink">{String(page)}</span>
                  </span>
                  <span>
                    <span className="text-ink-muted">Runtime version: </span>
                    <span className="font-mono text-ink">{String(runtime)}</span>
                  </span>
                  <span>
                    <span className="text-ink-muted">Runtime generation: </span>
                    <span className="font-mono text-ink">{String(gen)}</span>
                  </span>
                  {failCode ? (
                    <span className="text-danger">
                      Failure: <code>{String(failCode)}</code>
                    </span>
                  ) : null}
                </div>
              );
            })}
          </dl>

          {Array.isArray(result.steps) && result.steps.length > 0 ? (
            <ProfileStepsDetails items={result.steps} />
          ) : null}

          <pre className="ps-code max-h-[240px] overflow-auto rounded-[4px] border border-line-subtle bg-card p-2.5 font-mono text-[12px] text-ink-row whitespace-pre-wrap">
            {JSON.stringify(artifacts, null, 2)}
          </pre>

          <div className="flex items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              data-action="workflow-export-json"
              data-id={runId}
              disabled={busyExport}
              onClick={() => onExport(runId, "json")}
            >
              <Download className="h-3.5 w-3.5" />
              Export JSON
            </Button>
            <Button
              variant="outline"
              size="sm"
              data-action="workflow-export-csv"
              data-id={runId}
              disabled={busyExport}
              onClick={() => onExport(runId, "csv")}
            >
              <Download className="h-3.5 w-3.5" />
              Export CSV
            </Button>
          </div>
        </section>
      ) : null}
    </li>
  );
}
