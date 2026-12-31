import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, setAuthToken } from "@/api/client";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { ScraplingExtractPanel } from "@/components/engines/ScraplingExtractPanel";
import { Tooltip } from "@/components/ui/primitives";
import { EnginesScraplingView } from "@/components/views/EnginesScraplingView";
import { WorkflowsView } from "@/components/views/WorkflowsView";
import { workflowPageKey } from "@/lib/native-input";
import { AppProvider } from "@/lib/store";
import { RUNNING_PROFILE, SAMPLE_PROFILE } from "@/test/fixtures";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
const mockApi = vi.mocked(api);

vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: ({ count }: { count: number }) => ({
    getTotalSize: () => count * 52,
    getVirtualItems: () =>
      Array.from({ length: count }, (_, index) => ({
        index,
        key: index,
        start: index * 52,
        size: 52,
      })),
    measureElement: () => {},
  }),
}));

vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

function setRawDomValue(selector: string, value: string, isSelect = false) {
  const el = document.querySelector<HTMLInputElement | HTMLSelectElement>(selector);
  expect(el).not.toBeNull();
  el!.value = value;
  el!.dispatchEvent(new Event(isSelect ? "change" : "input", { bubbles: true }));
}

describe("Scrapling & Workflows UI parity", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    setAuthToken("");
    mockApi.getHealth.mockResolvedValue({ ok: true, version: "0.10.0" });
    mockApi.listProfiles.mockResolvedValue([SAMPLE_PROFILE, RUNNING_PROFILE]);
    mockApi.getScraplingStatus.mockResolvedValue({
      health: "healthy",
      ready: true,
      installed: true,
      installed_version: "0.5.4",
      active_version: "0.5.4",
      latest_upstream_version: "0.5.4",
      capabilities: {
        cdp_attach_engines: ["playwright", "patchright", "cloak"],
        cdp_attach_runtime_ready: true,
      },
    });
    mockApi.listProfilePages.mockResolvedValue({
      profile_id: RUNNING_PROFILE.id,
      session_generation: 2,
      pages: [
        {
          page_ref: "page-a",
          origin: "http://127.0.0.1:4100",
          title: "Marker A",
          profile_id: RUNNING_PROFILE.id,
          session_generation: 2,
        },
        {
          page_ref: "page-b",
          origin: "http://127.0.0.1:4100",
          profile_id: RUNNING_PROFILE.id,
          session_generation: 2,
        },
      ],
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("computes workflowPageKey matching dashboard/rust/model_app.rs", () => {
    expect(workflowPageKey("native-parser", "prof-2")).toBe("run_page_13_native-parser_prof-2");
    expect(workflowPageKey("bad/id", "prof-2")).toBe("");
    expect(workflowPageKey("good", "bad id")).toBe("");
  });

  it("gates .ps-side-foot.live behind 401 auth and accepts raw DOM token input", async () => {
    mockApi.getConfig.mockRejectedValueOnce(new ApiError("Unauthorized", 401));
    mockApi.listProfiles.mockRejectedValueOnce(new ApiError("Unauthorized", 401));
    mockApi.listWorkflows.mockResolvedValue({
      workflows: [
        {
          id: "native-parser",
          name: "Native parser acceptance",
          mode: "extract",
          retain_results: true,
          profile_ids: [RUNNING_PROFILE.id],
        },
      ],
    });

    render(<NumeraApp />);
    await waitFor(() => expect(document.querySelector("#form-token")).not.toBeNull());
    expect(document.querySelector(".ps-side-foot.live")).toBeNull();

    setRawDomValue("#form-token", "native-parser-acceptance-only", false);
    fireEvent.click(document.querySelector("[data-action=unlock]")!);

    await waitFor(() => expect(document.querySelector(".ps-side-foot.live")).not.toBeNull());
    fireEvent.click(document.querySelector("[data-action=nav][data-id=engines]")!);
    await waitFor(() => expect(document.body.textContent).toContain("healthy"));

    await waitFor(() =>
      expect(
        document.querySelector(`#parity-extract_profile option[value="${RUNNING_PROFILE.id}"]`),
      ).not.toBeNull(),
    );
    setRawDomValue("#parity-extract_profile", RUNNING_PROFILE.id, true);
    fireEvent.click(
      document.querySelector(`[data-action="parity-pages"][data-id="${RUNNING_PROFILE.id}"]`)!,
    );
    await waitFor(() =>
      expect(document.querySelector('#parity-extract_page option[value="page-a"]')).not.toBeNull(),
    );

    fireEvent.click(document.querySelector("[data-action=nav][data-id=workflows]")!);
    expect(screen.getByRole("heading", { name: /Saved workflows/i })).toBeTruthy();
    // Shared ownedPages persists synchronously across eager view navigation
    await waitFor(() =>
      expect(
        document.querySelector('select[data-field^="run_page_"] option[value="page-a"]'),
      ).not.toBeNull(),
    );
  });

  it("drives ScraplingExtractPanel via raw DOM events and renders preview metadata", async () => {
    mockApi.extractScrapling.mockResolvedValueOnce({
      job_id: "extract-1",
      status: "succeeded",
      page_ref: "page-a",
      runtime_version: "0.5.4",
      runtime_generation: "gen-42",
      rows: [{ text: "native-parser-marker-a" }],
      links: ["http://127.0.0.1:4100/next"],
      truncated: true,
      warnings: ["trimmed"],
      failure_code: "partial_notice",
    });

    wrap(<EnginesScraplingView />);
    await waitFor(() => expect(document.body.textContent).toContain("healthy"));
    await waitFor(() =>
      expect(
        document.querySelector(`#parity-extract_profile option[value="${RUNNING_PROFILE.id}"]`),
      ).not.toBeNull(),
    );

    setRawDomValue("#parity-extract_profile", RUNNING_PROFILE.id, true);
    fireEvent.click(
      document.querySelector(`[data-action="parity-pages"][data-id="${RUNNING_PROFILE.id}"]`)!,
    );
    await waitFor(() =>
      expect(document.querySelector('#parity-extract_page option[value="page-a"]')).not.toBeNull(),
    );

    setRawDomValue("#parity-extract_page", "page-a", true);
    setRawDomValue("#parity-extract_origin", "http://127.0.0.1:4100", false);
    setRawDomValue("#parity-extract_selector", "p.selected::text", false);

    fireEvent.click(screen.getByLabelText("Extract links"));
    fireEvent.click(screen.getByLabelText("Match selectors adaptively"));
    fireEvent.click(screen.getByLabelText("Pierce open Shadow DOM"));
    fireEvent.click(screen.getByLabelText("Wait for full load"));

    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);

    await waitFor(() => expect(screen.getByText("Extraction preview")).toBeInTheDocument());
    expect(document.body.textContent).toContain("native-parser-marker-a");
    expect(document.body.textContent).toContain("gen-42");
    expect(document.body.textContent).toContain("page-a");
    expect(document.body.textContent).toContain("partial_notice");

    expect(mockApi.extractScrapling).toHaveBeenCalledWith(
      expect.objectContaining({
        schema_version: 1,
        origin: "http://127.0.0.1:4100",
        selectors: ["p.selected::text"],
        mode: "owned_html",
        profile_id: RUNNING_PROFILE.id,
        page_ref: "page-a",
        extract_links: true,
        adaptive: true,
        pierce_shadow: true,
        load_dom: true,
      }),
    );
  });

  it("handles isolated_http, cdp_attach, cancel, validation, and page/extract errors", async () => {
    let resolveExtract!: (val: { status: string; rows: Array<never> }) => void;
    mockApi.extractScrapling.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveExtract = resolve;
        }),
    );
    mockApi.cancelScraplingExtraction.mockResolvedValueOnce({ ok: true });
    mockApi.listProfilePages.mockResolvedValueOnce({ pages: [] });

    wrap(
      <ScraplingExtractPanel
        scrapling={{
          health: "healthy",
          ready: true,
          installed: true,
          capabilities: { cdp_attach_runtime_ready: true },
        }}
      />,
    );
    await waitFor(() =>
      expect(
        document.querySelector(`#parity-extract_profile option[value="${RUNNING_PROFILE.id}"]`),
      ).not.toBeNull(),
    );

    // Empty pages branch
    setRawDomValue("#parity-extract_profile", RUNNING_PROFILE.id, true);
    fireEvent.click(document.querySelector("[data-action=parity-pages]")!);
    await waitFor(() => expect(screen.getByText("No eligible pages found.")).toBeInTheDocument());

    // Invalid origin validation
    setRawDomValue("#parity-extract_origin", "ftp://bad/path", false);
    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);
    expect(screen.getByRole("alert").textContent).toContain("authorized page origin");

    // Empty selector validation
    setRawDomValue("#parity-extract_origin", "https://example.org", false);
    setRawDomValue("#parity-extract_selector", "   ", false);
    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);
    expect(screen.getByRole("alert").textContent).toContain("CSS selector");

    // CDP attach mode + cancel path
    setRawDomValue("#parity-extract_mode", "cdp_attach", true);
    fireEvent.click(screen.getByLabelText("Use a new CDP context"));
    setRawDomValue("#parity-extract_selector", "main", false);
    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);

    await waitFor(() =>
      expect(document.querySelector("[data-action=scrapling-extract-cancel]")).not.toBeNull(),
    );
    fireEvent.click(document.querySelector("[data-action=scrapling-extract-cancel]")!);
    await waitFor(() => expect(mockApi.cancelScraplingExtraction).toHaveBeenCalled());
    resolveExtract({ status: "cancelled", rows: [] });
    await waitFor(() =>
      expect(document.querySelector("[data-action=scrapling-extract-cancel]")).toBeNull(),
    );

    // Isolated HTTP validation & success
    setRawDomValue("#parity-extract_mode", "isolated_http", true);
    setRawDomValue("#parity-extract_url", "https://other.example/page", false);
    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);
    expect(screen.getByRole("alert").textContent).toContain("URL at the authorized origin");

    mockApi.extractScrapling.mockRejectedValueOnce(new Error("boom"));
    setRawDomValue("#parity-extract_url", "https://example.org/page", false);
    fireEvent.click(document.querySelector("[data-action=scrapling-extract]")!);
    await waitFor(() => expect(screen.getByRole("alert").textContent).toContain("boom"));

    // Page load error branch
    setRawDomValue("#parity-extract_mode", "owned_html", true);
    mockApi.listProfilePages.mockRejectedValueOnce(new Error("pages offline"));
    setRawDomValue("#parity-extract_profile", RUNNING_PROFILE.id, true);
    fireEvent.click(document.querySelector("[data-action=parity-pages]")!);
    await waitFor(() => expect(screen.getByText("pages offline")).toBeInTheDocument());
  });

  it("binds workflow pages, previews retained artifacts, exports exact blobs, and expands failures", async () => {
    const blobs: Array<{ type: string; text: string }> = [];
    const createObjSpy = vi
      .spyOn(URL, "createObjectURL")
      .mockImplementation((obj: Blob | MediaSource) => {
        const b = obj as Blob;
        void b.text().then((text) => blobs.push({ type: b.type, text }));
        return "blob:mock-url";
      });
    const revokeSpy = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
    const anchorClickSpy = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(() => {});

    mockApi.listWorkflows.mockResolvedValue({
      workflows: [
        {
          id: "native-parser",
          name: "Native parser acceptance",
          mode: "extract",
          retain_results: true,
          profile_ids: [RUNNING_PROFILE.id],
        },
        {
          id: "no-retain",
          name: "Foreground only",
          mode: "extract",
          retain_results: false,
          profile_ids: [RUNNING_PROFILE.id],
        },
      ],
    });
    mockApi.listWorkflowRuns.mockResolvedValue({
      runs: [
        {
          run_id: "run-ok",
          workflow_id: "native-parser",
          status: "completed",
          outcome: "succeeded",
          retain_results: true,
          result_ref: "res-1",
        },
        {
          run_id: "run-fail",
          workflow_id: "native-parser",
          status: "failed",
          outcome: "failed",
          retain_results: true,
          failure_code: "page_ambiguous",
          per_profile_results: [
            {
              profile_id: RUNNING_PROFILE.id,
              outcome: "failed",
              failure_code: "page_ambiguous",
              steps: [
                {
                  step: 1,
                  status: "failed",
                  outcome: "failed",
                  matches: 0,
                  truncated: true,
                  failure_code: "page_ambiguous",
                },
              ],
            },
          ],
        },
        {
          run_id: "run-active",
          workflow_id: "native-parser",
          status: "running",
        },
      ],
    });
    mockApi.runWorkflow.mockResolvedValue({ run_id: "run-new", status: "queued" });
    mockApi.getWorkflowRunResults.mockResolvedValueOnce({
      run_id: "run-ok",
      workflow_revision: 1,
      artifacts: [
        {
          result: {
            page_ref: "page-a",
            runtime_version: "0.5.4",
            runtime_generation: "gen-42",
            rows: [{ text: "native-parser-marker-a" }],
          },
        },
      ],
      steps: [{ step: 1, status: "succeeded", outcome: "succeeded", matches: 1 }],
    });
    const jsonContent = JSON.stringify([{ marker: "native-parser-marker-a" }]);
    const csvContent = "marker\nnative-parser-marker-a\n";
    mockApi.exportWorkflowRun
      .mockResolvedValueOnce({ run_id: "run-ok", format: "json", content: jsonContent })
      .mockResolvedValueOnce({ run_id: "run-ok", format: "csv", content: csvContent });

    wrap(<WorkflowsView />);
    await waitFor(() => expect(screen.getByText("Native parser acceptance")).toBeInTheDocument());
    expect(screen.getByText(/does not retain results/i)).toBeInTheDocument();

    // Unbound run omits page_bindings
    fireEvent.click(
      document.querySelector('[data-action="workflow-run"][data-id="native-parser"]')!,
    );
    await waitFor(() =>
      expect(mockApi.runWorkflow).toHaveBeenCalledWith("native-parser", { background: true }),
    );

    // Load pages and run bound
    fireEvent.click(
      document.querySelector(`[data-action="parity-pages"][data-id="${RUNNING_PROFILE.id}"]`)!,
    );
    await waitFor(() =>
      expect(
        document.querySelector('select[data-field^="run_page_"] option[value="page-a"]'),
      ).not.toBeNull(),
    );
    setRawDomValue('select[data-field^="run_page_"]', "page-a", true);
    fireEvent.click(
      document.querySelector('[data-action="workflow-run"][data-id="native-parser"]')!,
    );
    await waitFor(() =>
      expect(mockApi.runWorkflow).toHaveBeenCalledWith("native-parser", {
        background: true,
        page_bindings: { [RUNNING_PROFILE.id]: "page-a" },
      }),
    );

    // Refresh button selector
    fireEvent.click(document.querySelector('[data-action="workflow-refresh"]')!);

    // View results inside closest('li')
    const okBtn = document.querySelector('[data-action="workflow-results"][data-id="run-ok"]')!;
    fireEvent.click(okBtn);
    await waitFor(() =>
      expect(okBtn.closest("li")?.querySelector("section.ps-workflow-artifacts")).not.toBeNull(),
    );
    const artifactText = okBtn
      .closest("li")!
      .querySelector("section.ps-workflow-artifacts")!.textContent!;
    expect(artifactText).toContain("native-parser-marker-a");
    expect(artifactText).toContain("gen-42");
    expect(artifactText).toContain("page-a");

    // Export JSON and CSV blobs with exact MIME types
    fireEvent.click(
      document.querySelector('[data-action="workflow-export-json"][data-id="run-ok"]')!,
    );
    await waitFor(() => expect(blobs.length).toBe(1));
    const csvBtn = document.querySelector<HTMLButtonElement>(
      '[data-action="workflow-export-csv"][data-id="run-ok"]',
    )!;
    await waitFor(() => expect(csvBtn.disabled).toBe(false));
    fireEvent.click(csvBtn);
    await waitFor(() => expect(blobs.length).toBe(2));
    expect(blobs[0]).toEqual({ type: "application/json", text: jsonContent });
    expect(blobs[1]).toEqual({ type: "text/csv", text: csvContent });
    expect(anchorClickSpy).toHaveBeenCalledTimes(2);
    expect(createObjSpy).toHaveBeenCalledTimes(2);
    expect(revokeSpy).toBeDefined();

    // Failed run expands <details> to show page_ambiguous
    const failBtn = document.querySelector('[data-action="workflow-results"][data-id="run-fail"]')!;
    const failRow = failBtn.closest("li")!;
    for (const summary of failRow.querySelectorAll("details > summary")) {
      fireEvent.click(summary);
    }
    expect(failRow.textContent).toContain("page_ambiguous");

    // Cancel active run
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(mockApi.cancelWorkflowRun).toHaveBeenCalledWith("run-active"));

    // Expired results & export errors
    mockApi.getWorkflowRunResults.mockRejectedValueOnce(
      new ApiError("gone", 410, "result_expired"),
    );
    fireEvent.click(okBtn);
    await waitFor(() => expect(screen.getByText(/retained result expired/i)).toBeInTheDocument());

    mockApi.exportWorkflowRun.mockRejectedValueOnce(new ApiError("gone", 410, "result_expired"));
    fireEvent.click(
      document.querySelector('[data-action="workflow-export-json"][data-id="run-ok"]')!,
    );
    await waitFor(() => expect(mockApi.exportWorkflowRun).toHaveBeenCalledTimes(3));
  });

  it("covers fallback metadata, cancelled runs, empty/error pages, and invalid export payloads", async () => {
    mockApi.listWorkflows.mockResolvedValue({
      workflows: [
        {
          id: "wf-meta",
          mode: "extract",
          retain_results: true,
          profile_ids: [RUNNING_PROFILE.id, "bad/id"],
        },
      ],
    });
    mockApi.listWorkflowRuns.mockResolvedValue({
      runs: [
        {
          run_id: "run-cancel",
          status: "running",
          cancelled: true,
          per_profile_results: [{ steps: [{ status: "failed", failure_code: "step_err" }] }],
        },
        {
          run_id: "run-flat",
          workflow_id: "wf-meta",
          status: "completed",
          outcome: "succeeded",
          retain_results: true,
          result_ref: "res-flat",
          per_profile_results: [{ profile_id: "p-empty", outcome: "ok", steps: [] }],
        },
        {
          run_id: "run-neutral",
          status: "queued",
          outcome: "pending",
        },
      ],
    });
    mockApi.getWorkflowRunResults.mockResolvedValueOnce({
      run_id: "run-flat",
      artifacts: [{ failure_code: "art_err" }],
      steps: [{ truncated: true, failure_code: "flat_step_err" }],
    });
    mockApi.listProfilePages
      .mockResolvedValueOnce({ pages: [] })
      .mockRejectedValueOnce(new Error("page boom"));
    mockApi.exportWorkflowRun
      .mockResolvedValueOnce({ run_id: "run-flat", format: "json" })
      .mockRejectedValueOnce(new Error("export boom"));

    wrap(<WorkflowsView />);
    await waitFor(() => expect(screen.getByText(/Cancellation requested/i)).toBeInTheDocument());

    // Load empty pages, then page error
    const refreshPagesBtn = document.querySelector(
      `[data-action="parity-pages"][data-id="${RUNNING_PROFILE.id}"]`,
    )!;
    fireEvent.click(refreshPagesBtn);
    await waitFor(() => expect(screen.getByText("No eligible pages found.")).toBeInTheDocument());
    fireEvent.click(refreshPagesBtn);
    await waitFor(() => expect(screen.getByText("page boom")).toBeInTheDocument());

    // Flat artifact metadata fallbacks + invalid export + generic export error
    const flatBtn = document.querySelector('[data-action="workflow-results"][data-id="run-flat"]')!;
    fireEvent.click(flatBtn);
    await waitFor(() => expect(document.body.textContent).toContain("art_err"));
    expect(document.body.textContent).toContain("flat_step_err");

    fireEvent.click(
      document.querySelector('[data-action="workflow-export-json"][data-id="run-flat"]')!,
    );
    await waitFor(() => expect(mockApi.exportWorkflowRun).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(
        document.querySelector<HTMLButtonElement>(
          '[data-action="workflow-export-csv"][data-id="run-flat"]',
        )!.disabled,
      ).toBe(false),
    );
    fireEvent.click(
      document.querySelector('[data-action="workflow-export-csv"][data-id="run-flat"]')!,
    );
    await waitFor(() => expect(mockApi.exportWorkflowRun).toHaveBeenCalledTimes(2));

    // Non-410 load results error
    mockApi.getWorkflowRunResults.mockRejectedValueOnce(new Error("results boom"));
    fireEvent.click(flatBtn);
    await waitFor(() => expect(screen.getByText("results boom")).toBeInTheDocument());
  });
});
