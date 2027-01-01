import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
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

describe("profiles, columns, inline editing, and store branch finish", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    delete window.__NUMERA_UPDATES__;
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("covers ProfilesView sorting, search by notes/tags/proxy, inline rename & note, Run/Stop, and risk audit", async () => {
    const originalList = mockApi.listProfiles.getMockImplementation();
    window.localStorage.setItem("numera.sidebarCollapsed", "1");
    window.localStorage.setItem(
      "numera.columns",
      JSON.stringify(["tags", "folders", "os", "engine", "audit", "lastActive"]),
    );

    mockApi.getConfig.mockResolvedValueOnce({
      folders: [],
    });
    mockApi.listProfiles.mockResolvedValue([
      {
        ...SAMPLE_PROFILE,
        id: "pr-pin",
        name: "Alpha Pinned",
        folder: "Work",
        pinned: true,
        status: "running",
        os: "Windows",
        webglRenderer: "Apple M3 Max",
        tags: ["vip"],
        notes: "special-note-xyz",
        proxy: { type: "http", host: "198.51.100.7", port: "8080", country: null },
      },
      {
        ...SAMPLE_PROFILE,
        id: "pr-idle",
        name: "Beta Idle",
        folder: "Personal",
        pinned: false,
        status: "stopped",
        tags: [],
        notes: "",
        proxy: null,
      },
    ]);
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Alpha Pinned")).toBeInTheDocument());

    // Sort by Status twice (asc -> desc), then Name twice (asc -> desc)
    const statusSort = screen.getByRole("button", { name: "Status" });
    fireEvent.click(statusSort);
    fireEvent.click(statusSort);
    const nameSort = screen.getByRole("button", { name: "Name" });
    fireEvent.click(nameSort);
    fireEvent.click(nameSort);

    // Search by notes, tags, proxy host, then clear
    fireEvent.click(screen.getByRole("button", { name: "Search profiles" }));
    const searchInput = await screen.findByPlaceholderText("Search profiles...");
    fireEvent.change(searchInput, { target: { value: "special-note-xyz" } });
    expect(screen.getByText("Alpha Pinned")).toBeInTheDocument();
    expect(screen.queryByText("Beta Idle")).not.toBeInTheDocument();
    fireEvent.change(searchInput, { target: { value: "vip" } });
    expect(screen.getByText("Alpha Pinned")).toBeInTheDocument();
    fireEvent.change(searchInput, { target: { value: "198.51.100.7" } });
    expect(screen.getByText("Alpha Pinned")).toBeInTheDocument();
    fireEvent.change(searchInput, { target: { value: "no-such-profile" } });
    expect(screen.queryByText("Alpha Pinned")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Close search" }));

    // Select all then deselect all
    const selectAll = screen.getByLabelText("Select all profiles");
    fireEvent.click(selectAll);
    fireEvent.click(selectAll);

    // Stop running & Run a server-confirmed stopped profile
    fireEvent.click(screen.getByRole("button", { name: "Stop" }));
    fireEvent.click(screen.getByRole("button", { name: "Run" }));
    await waitFor(() => expect(mockApi.stopProfile).toHaveBeenCalled());

    // Inline Rename: Enter saves, Escape cancels
    fireEvent.doubleClick(screen.getByText("Beta Idle"));
    const renameInput = screen.getByDisplayValue("Beta Idle");
    fireEvent.change(renameInput, { target: { value: "Beta Renamed" } });
    fireEvent.keyDown(renameInput, { key: "Enter" });
    await waitFor(() => expect(mockApi.updateProfile).toHaveBeenCalled());

    fireEvent.doubleClick(screen.getByText("Alpha Pinned"));
    const renameEsc = screen.getByDisplayValue("Alpha Pinned");
    fireEvent.keyDown(renameEsc, { key: "Escape" });

    // Inline Note: Enter saves, Escape cancels
    fireEvent.click(screen.getByText("special-note-xyz"));
    const noteInput = screen.getByDisplayValue("special-note-xyz");
    fireEvent.change(noteInput, { target: { value: "updated-note" } });
    fireEvent.keyDown(noteInput, { key: "Enter" });
    await waitFor(() => expect(mockApi.updateProfile).toHaveBeenCalledTimes(2));

    fireEvent.click(screen.getByText("Add note"));
    fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });

    if (originalList) {
      mockApi.listProfiles.mockImplementation(originalList);
    }
  });

  it("covers ProfilesView with partial optional columns hidden", async () => {
    window.localStorage.setItem("numera.columns", JSON.stringify(["tags"]));
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    await waitFor(() => expect(screen.queryByText("Last Active")).not.toBeInTheDocument());
    expect(screen.getByText("Tags")).toBeInTheDocument();
  });

  it("covers store.tsx invalid localStorage JSON and offline health state", async () => {
    window.localStorage.setItem("numera.columns", "{not-json");
    mockApi.getHealth.mockRejectedValueOnce(new Error("offline"));
    render(<NumeraApp />);
    await waitFor(() => expect(mockApi.getHealth).toHaveBeenCalled());
  });

  it("covers store.tsx envelope variants, QuickDrawer cookie/error/Escape, and WorkflowsView empty fields", async () => {
    const origProfiles = mockApi.listProfiles.getMockImplementation();
    const origTrash = mockApi.listTrash.getMockImplementation();
    const origExt = mockApi.listExtensions.getMockImplementation();
    const origCookies = mockApi.getProfileCookies.getMockImplementation();

    mockApi.listProfiles.mockResolvedValue([
      {
        ...SAMPLE_PROFILE,
        id: "qd-1",
        name: "Drawer Target",
        folder: "",
        status: "running",
        proxy: { type: "http", host: "198.51.100.9", port: "8080", country: null },
        ipBased: [],
        geo: "",
        locale: "",
        tags: [],
      },
    ]);
    mockApi.listTrash.mockResolvedValueOnce({ profiles: [] });
    mockApi.listExtensions.mockResolvedValueOnce({ items: [] });
    mockApi.getProfileCookies.mockResolvedValueOnce({
      cookies: [{ name: "sid", domain: ".example.org" }],
    });
    mockApi.regenerateIdentity.mockRejectedValueOnce(new Error("regen boom"));

    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Drawer Target")).toBeInTheDocument());

    // Open QuickDrawer
    fireEvent.click(screen.getByLabelText("Quick settings for Drawer Target"));
    await waitFor(() => expect(screen.getByText("New fingerprint")).toBeInTheDocument());
    expect(screen.getByText(/No folder/i)).toBeInTheDocument();

    // Refresh fingerprint error path
    fireEvent.click(screen.getByRole("button", { name: "Refresh fingerprint" }));
    await waitFor(() => expect(mockApi.regenerateIdentity).toHaveBeenCalledWith("qd-1"));

    // Escape closes QuickDrawer
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByText("New fingerprint")).not.toBeInTheDocument());

    // Test toggle select & deselect
    const chk = screen.getByLabelText("Select Drawer Target");
    fireEvent.click(chk);
    fireEvent.click(chk);

    // Restore mocks
    if (origProfiles) {
      mockApi.listProfiles.mockImplementation(origProfiles);
    }
    if (origTrash) {
      mockApi.listTrash.mockImplementation(origTrash);
    }
    if (origExt) {
      mockApi.listExtensions.mockImplementation(origExt);
    }
    if (origCookies) {
      mockApi.getProfileCookies.mockImplementation(origCookies);
    }
  });

  it("covers QuickDrawer cookie failure & Stop, store unknown envelopes, and WorkflowsView reject/object paths", async () => {
    const origProfiles = mockApi.listProfiles.getMockImplementation();
    const origTrash = mockApi.listTrash.getMockImplementation();
    const origExt = mockApi.listExtensions.getMockImplementation();
    const origCookies = mockApi.getProfileCookies.getMockImplementation();

    mockApi.listProfiles.mockResolvedValue([
      {
        ...SAMPLE_PROFILE,
        id: "qd-2",
        name: "Stop Target",
        folder: "Work",
        status: "running",
      },
    ]);
    mockApi.listTrash.mockResolvedValueOnce({});
    mockApi.listExtensions.mockResolvedValueOnce({});
    mockApi.getProfileCookies.mockRejectedValueOnce(new Error("cookie fail"));
    mockApi.listWorkflows.mockResolvedValueOnce({ workflows: [{ id: "wf-1" }] });
    mockApi.listWorkflowRuns.mockResolvedValueOnce({ runs: [{ id: "r-1" }] });
    mockApi.runWorkflow.mockRejectedValueOnce(new Error("run wf fail"));
    mockApi.deleteWorkflow.mockRejectedValueOnce(new Error("del wf fail"));

    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Stop Target")).toBeInTheDocument());

    fireEvent.click(screen.getByLabelText("Quick settings for Stop Target"));
    await waitFor(() => expect(screen.getByText("New fingerprint")).toBeInTheDocument());
    const stopButtons = screen.getAllByRole("button", { name: "Stop" });
    const drawerStop = stopButtons.at(-1);
    if (drawerStop) {
      fireEvent.click(drawerStop);
    }
    await waitFor(() => expect(mockApi.stopProfile).toHaveBeenCalledWith("qd-2"));

    // Navigate to Workflows
    fireEvent.click(screen.getByRole("button", { name: "Workflows" }));
    await waitFor(() => expect(screen.getAllByText("wf-1").length).toBeGreaterThan(0));
    fireEvent.click(screen.getByRole("button", { name: "Run" }));
    await waitFor(() =>
      expect(mockApi.runWorkflow).toHaveBeenCalledWith("wf-1", { background: false }),
    );

    if (origProfiles) {
      mockApi.listProfiles.mockImplementation(origProfiles);
    }
    if (origTrash) {
      mockApi.listTrash.mockImplementation(origTrash);
    }
    if (origExt) {
      mockApi.listExtensions.mockImplementation(origExt);
    }
    if (origCookies) {
      mockApi.getProfileCookies.mockImplementation(origCookies);
    }
  });
});
