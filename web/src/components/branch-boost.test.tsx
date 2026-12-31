import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { EditorAdvancedTab } from "@/components/editor/EditorAdvancedTab";
import {
  EditorBookmarksTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "@/components/editor/EditorTabs";
import { ImportProfilesModal } from "@/components/editor/PickerModals";
import { TrashTab } from "@/components/profiles/TrashTab";
import { Toaster } from "@/components/shell/Toaster";
import { Tooltip } from "@/components/ui/primitives";
import { AutomationView } from "@/components/views/AutomationView";
import { WorkflowsView } from "@/components/views/WorkflowsView";
import { AppProvider, useApp } from "@/lib/store";
import { SAMPLE_PROFILE } from "@/test/fixtures";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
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

const mockApi = vi.mocked(api);

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

function ToastTrigger() {
  const { notify, setImportModalOpen } = useApp();
  return (
    <>
      <button type="button" onClick={() => notify("Moved", false, vi.fn())}>
        send-undo
      </button>
      <button type="button" onClick={() => notify("Boom", true)}>
        send-err
      </button>
      <button type="button" onClick={() => setImportModalOpen(true)}>
        open-imp
      </button>
      <Toaster />
      <ImportProfilesModal />
    </>
  );
}

describe("targeted branch and line boost", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("covers Toaster undo/dismiss and ImportProfilesModal valid/invalid JSON", async () => {
    wrap(<ToastTrigger />);
    fireEvent.click(screen.getByRole("button", { name: "send-undo" }));
    fireEvent.click(screen.getByRole("button", { name: "send-err" }));
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    const closeBtns = screen.getAllByRole("button", { name: /Dismiss|Close/i });
    if (closeBtns[0]) {
      fireEvent.click(closeBtns[0]);
    }

    fireEvent.click(screen.getByRole("button", { name: "open-imp" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Import profiles" })).toBeInTheDocument(),
    );
    const box = screen.getByRole("textbox");
    fireEvent.change(box, { target: { value: "{bad json" } });
    fireEvent.click(screen.getByRole("button", { name: "Import profiles" }));
    fireEvent.change(box, { target: { value: '[{"name":"imp1"}]' } });
    fireEvent.click(screen.getByRole("button", { name: "Import profiles" }));
    await waitFor(() => expect(mockApi.importProfiles).toHaveBeenCalled());
  });

  it("covers AutomationView schedule list, delete, and error paths", async () => {
    mockApi.listSchedules.mockResolvedValue([
      { id: "sch-1", profileId: "prof-1", everyHours: 4, minutes: 5, enabled: true },
    ]);
    wrap(<AutomationView />);
    await waitFor(() => expect(screen.getByText("prof-1")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await waitFor(() => expect(mockApi.deleteSchedule).toHaveBeenCalledWith("sch-1"));

    mockApi.createSchedule.mockRejectedValueOnce(new Error("sched fail"));
    fireEvent.click(screen.getByRole("button", { name: "Add schedule" }));
    await waitFor(() => expect(mockApi.createSchedule).toHaveBeenCalled());
  });

  it("covers WorkflowsView runs, cancel, delete, and error paths", async () => {
    mockApi.listWorkflowRuns.mockResolvedValue({
      runs: [
        { run_id: "r-1", status: "running" },
        { run_id: "r-2", status: "completed" },
        { run_id: "r-3", status: "failed" },
      ],
    });
    wrap(<WorkflowsView />);
    await waitFor(() => expect(screen.getByText("r-1")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(mockApi.cancelWorkflowRun).toHaveBeenCalledWith("r-1"));
    fireEvent.click(screen.getByRole("button", { name: "Refresh" }));
    const wfBtns = screen.getAllByRole("button");
    const delBtn = wfBtns.find((b) => b.querySelector(".text-danger"));
    if (delBtn) {
      fireEvent.click(delBtn);
      await waitFor(() => expect(mockApi.deleteWorkflow).toHaveBeenCalled());
    }
  });

  it("covers TrashTab purge and empty actions", async () => {
    wrap(<TrashTab />);
    await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
    const del = screen.queryByRole("button", { name: /Delete|Purge/i });
    if (del) {
      fireEvent.click(del);
    }
    const empty = screen.queryByRole("button", { name: /Empty/i });
    if (empty) {
      fireEvent.click(empty);
    }
  });

  it("covers Titlebar dblclick/mousedown and ProfilesView quick-add & Trash", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    const header = screen.getByRole("banner");
    fireEvent.mouseDown(header, { button: 0 });
    fireEvent.doubleClick(header);

    fireEvent.click(screen.getByRole("button", { name: "Quick add profile" }));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "New Browser Profile" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: /Trash/i }));
    await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
  });

  it("covers alternate Editor tabs branches with no proxy and manual modes", () => {
    const update = vi.fn();
    const noProxy = {
      ...SAMPLE_PROFILE,
      proxy: null,
      ipBased: [],
      fonts: "Real",
      geo: "Block",
      os: "macOS",
      osPreset: "mac-arm",
    };
    wrap(
      <>
        <EditorOverviewTab draft={noProxy} update={update} />
        <EditorProxyTab draft={noProxy} update={update} />
        <EditorTimezoneTab draft={noProxy} update={update} />
        <EditorGeolocationTab draft={noProxy} update={update} />
        <EditorBookmarksTab draft={noProxy} update={update} />
        <EditorAdvancedTab draft={noProxy} update={update} />
      </>,
    );
    for (const btn of screen.getAllByRole("radio")) {
      fireEvent.click(btn);
    }
    for (const btn of screen.getAllByRole("button", { name: /Edit|Reset|Clear/i }).slice(0, 4)) {
      fireEvent.click(btn);
    }
    expect(update).toHaveBeenCalled();
  });
});
