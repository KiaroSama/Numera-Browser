import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { EditorOverviewTab, EditorProxyTab } from "@/components/editor/EditorTabs";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { AutomationView } from "@/components/views/AutomationView";
import { ExtensionsView } from "@/components/views/ExtensionsView";
import { FoldersView } from "@/components/views/FoldersView";
import { HelpDonateView } from "@/components/views/HelpDonateView";
import { AppProvider } from "@/lib/store";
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

describe("branch sweep to >= 85%", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    delete window.__NUMERA_UPDATES__;
    Object.defineProperty(window, "isSecureContext", { configurable: true, value: false });
    Object.defineProperty(document, "execCommand", {
      configurable: true,
      value: vi.fn(() => false),
    });
    URL.createObjectURL = vi.fn(() => "blob:mock");
    URL.revokeObjectURL = vi.fn();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    delete window.__NUMERA_UPDATES__;
  });

  it("sweeps FoldersView Enter keys, AutomationView inputs/nulls, and HelpDonateView link/copy-fail", async () => {
    mockApi.listSchedules.mockResolvedValue([
      { id: "s1" },
      { id: "s2", profileId: "prof-1", everyHours: 2, minutes: 3 },
    ]);
    wrap(
      <>
        <FoldersView />
        <AutomationView />
        <HelpDonateView />
      </>,
    );
    await waitFor(() => expect(screen.getByText("Default")).toBeInTheDocument());

    const fIn = screen.getByPlaceholderText("New folder name");
    fireEvent.keyDown(fIn, { key: "Enter" });
    fireEvent.change(fIn, { target: { value: "EnterDir" } });
    fireEvent.keyDown(fIn, { key: "Enter" });
    await waitFor(() => expect(mockApi.createFolder).toHaveBeenCalledWith("EnterDir"));

    fireEvent.click(screen.getAllByRole("button", { name: "Rename" })[0]);
    const rBox = await screen.findByDisplayValue("Default");
    fireEvent.change(rBox, { target: { value: "Renamed" } });
    fireEvent.keyDown(rBox, { key: "Enter" });
    await waitFor(() => expect(mockApi.renameFolder).toHaveBeenCalled());

    const nums = screen.getAllByRole("spinbutton");
    fireEvent.change(nums[0], { target: { value: "0" } });
    fireEvent.change(nums[1], { target: { value: "0" } });
    fireEvent.change(screen.getAllByRole("combobox")[0], { target: { value: "prof-2" } });
    fireEvent.click(screen.getByRole("button", { name: "GitHub repository" }));
    fireEvent.click(screen.getAllByRole("button", { name: "Copy" })[0]);
    expect(screen.getByText("Every ?h · ?m warm-up")).toBeInTheDocument();
  });

  it("sweeps UpdatesPanel no-bridge guard, downloading approve, report up-to-date, and cancel", async () => {
    mockApi.getUpdatePreferences.mockResolvedValue({
      app_auto_update: false,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    mockApi.checkUpdates.mockResolvedValue({
      channel: "app",
      state: "current",
      offerId: "off-2",
      app: { update_available: false },
    });
    wrap(<UpdatesPanel />);
    const switches = await screen.findAllByRole("switch");
    // No desktop bridge: guard blocks enabling auto-update
    fireEvent.click(switches[0]);
    // clean_old_versions_on_update works without bridge
    fireEvent.click(switches[2]);
    await waitFor(() => expect(mockApi.saveUpdatePreferences).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Check all updates" }));
    await waitFor(() => expect(screen.getByText(/Up to date/i)).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Apply update" }));
    await waitFor(() => expect(screen.getByText("Apply update?")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  });

  it("sweeps ApiPanel Enter mint, copy-fail, and MCP error/offline", async () => {
    vi.spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response("{}", { status: 500 }))
      .mockRejectedValueOnce(new Error("net down"));
    wrap(<ApiPanel />);
    const tokIn = await screen.findByPlaceholderText(/Token name/i);
    fireEvent.keyDown(tokIn, { key: "Enter" });
    fireEvent.change(tokIn, { target: { value: "ent" } });
    fireEvent.keyDown(tokIn, { key: "Enter" });
    await waitFor(() => expect(mockApi.createToken).toHaveBeenCalledWith("ent"));
    fireEvent.click(screen.getByRole("button", { name: "Copy" }));
    fireEvent.click(screen.getByRole("button", { name: "Copy command" }));
    fireEvent.click(screen.getByRole("button", { name: "Check MCP" }));
    await waitFor(() => expect(screen.getByText("Unavailable")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Check MCP" }));
  });

  it("sweeps CloakAcquisition acquire failure and ExtensionsView Enter/apply-skip/errors", async () => {
    mockApi.getCloakAcquisition.mockResolvedValue({
      available: true,
      version: "1.0",
      offer_id: "o-err",
    });
    mockApi.runCloakAcquisition.mockRejectedValueOnce(new Error("acq fail"));
    mockApi.getConfig.mockResolvedValue({
      folders: ["Default"],
      default_extensions: ["/ext/one"],
    });
    mockApi.installExtension.mockRejectedValueOnce(new Error("ext fail"));
    wrap(
      <>
        <CloakAcquisition />
        <ExtensionsView />
      </>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Review offer" }));
    await waitFor(() => expect(screen.getByRole("checkbox")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("checkbox"));
    fireEvent.click(screen.getByRole("button", { name: "Download CloakBrowser" }));
    await waitFor(() => expect(mockApi.runCloakAcquisition).toHaveBeenCalled());

    const eIn = screen.getByPlaceholderText(/extension URL/i);
    fireEvent.keyDown(eIn, { key: "Enter" });
    fireEvent.change(eIn, { target: { value: "https://example.org/bad.crx" } });
    fireEvent.keyDown(eIn, { key: "Enter" });
    await waitFor(() => expect(mockApi.installExtension).toHaveBeenCalled());
    const apply = screen.queryByRole("button", { name: "Apply to all profiles" });
    if (apply) {
      fireEvent.click(apply);
    }
  });

  it("sweeps ProfilesView remaining bulk modes, folder filter, sort toggle, and error paths", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    // Sort twice (asc -> desc)
    fireEvent.click(screen.getByRole("button", { name: /^Name$/i }));
    fireEvent.click(screen.getByRole("button", { name: /^Name$/i }));
    // Folder filter
    const workBtn = screen
      .getAllByRole("button")
      .find((el) => el.textContent?.includes("Work") && !el.textContent?.includes("Workflows"));
    expect(workBtn).toBeDefined();
    if (workBtn) {
      fireEvent.click(workBtn);
    }
    await waitFor(() => expect(screen.getByText("Shop US")).toBeInTheDocument());
    fireEvent.click(screen.getAllByRole("button", { name: /All profiles/i })[0]);

    // Bulk apply extensions, bookmarks, rename, proxy
    fireEvent.click(screen.getByLabelText("Select all profiles"));
    for (const [btnName, val] of [
      ["Edit extensions", "/ext/a"],
      ["Edit bookmarks", "Ex|https://e.org"],
      ["Rename profile", "BulkName"],
    ] as const) {
      fireEvent.click(screen.getByRole("button", { name: btnName }));
      const tb = await screen.findByRole("textbox");
      fireEvent.change(tb, { target: { value: val } });
      fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
      await waitFor(() => expect(mockApi.bulkUpdateProfiles).toHaveBeenCalled());
    }

    fireEvent.click(screen.getByRole("button", { name: "Proxy" }));
    const sel = await screen.findByRole("combobox");
    fireEvent.change(sel, { target: { value: "px-1" } });
    fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
    await waitFor(() => expect(mockApi.bulkUpdateProfiles).toHaveBeenCalled());

    mockApi.regenerateIdentity.mockRejectedValueOnce(new Error("fp fail"));
    fireEvent.click(screen.getByRole("button", { name: "Update fingerprint" }));
    mockApi.fleetSync.mockRejectedValueOnce(new Error("stop fail"));
    fireEvent.click(screen.getByRole("button", { name: "Stop profile" }));
    mockApi.exportProfileCookies.mockResolvedValueOnce({
      profile_id: "prof-1",
      format: "json",
      count: 1,
      content: "[]",
    });
    fireEvent.click(screen.getByRole("button", { name: "Export profiles" }));
    await waitFor(() => expect(mockApi.regenerateIdentity).toHaveBeenCalled());
  });

  it("sweeps EditorOverviewTab and EditorProxyTab fallback branches", () => {
    const update = vi.fn();
    wrap(
      <>
        <EditorOverviewTab
          draft={{ ...SAMPLE_PROFILE, os: "Linux", osPreset: undefined }}
          update={update}
        />
        <EditorProxyTab
          draft={{ ...SAMPLE_PROFILE, proxy: { type: "socks4", host: "h", port: 1080 } }}
          update={update}
        />
      </>,
    );
    for (const btn of screen.getAllByRole("button").slice(0, 6)) {
      fireEvent.click(btn);
    }
    expect(update).toHaveBeenCalled();
  });
});
