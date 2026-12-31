import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { CachePanel } from "@/components/settings/CachePanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { CommandPalette } from "@/components/shell/CommandPalette";
import { Titlebar } from "@/components/shell/Titlebar";
import { Tooltip } from "@/components/ui/primitives";
import { AutomationView } from "@/components/views/AutomationView";
import { EnginesScraplingView } from "@/components/views/EnginesScraplingView";
import { ProxiesView } from "@/components/views/ProxiesView";
import { WorkflowsView } from "@/components/views/WorkflowsView";
import { AppProvider } from "@/lib/store";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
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

describe("deep interactive coverage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
    Object.defineProperty(window, "__NUMERA_UPDATES__", {
      configurable: true,
      value: { endpoint: "http://127.0.0.1:4567", token: "a".repeat(40) },
    });
    vi.spyOn(globalThis, "fetch").mockImplementation(async (input) => {
      const url = String(input);
      if (url.endsWith("/status")) {
        return new Response(
          JSON.stringify({ state: "ready", offer: { id: "desk-1", version: "0.10.1" } }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/mcp")) {
        return new Response(
          JSON.stringify({ jsonrpc: "2.0", id: "dashboard-ping", result: { ok: true } }),
          { status: 200 },
        );
      }
      return new Response(JSON.stringify({ ok: true, action: "minimize", maximized: true }), {
        status: 200,
      });
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    delete window.__NUMERA_UPDATES__;
  });

  it("exercises UpdatesPanel prefs, bridge approval, channel checks, and apply", async () => {
    mockApi.getUpdatePreferences.mockResolvedValue({
      app_auto_update: false,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    mockApi.saveUpdatePreferences.mockResolvedValue({
      app_auto_update: true,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    mockApi.checkUpdates.mockResolvedValue({
      channel: "all",
      state: "available",
      offerId: "off-1",
      app: { current_version: "0.10.0", latest_version: "0.10.1", update_available: true },
    });

    wrap(<UpdatesPanel />);
    await waitFor(() => expect(screen.getByText("Desktop updater")).toBeInTheDocument());
    await waitFor(() => expect(screen.getByText("Preferences")).toBeInTheDocument());

    const switches = await screen.findAllByRole("switch");
    fireEvent.click(switches[0]);
    await waitFor(() => expect(mockApi.saveUpdatePreferences).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Review update" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Approve" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Approve" }));

    fireEvent.click(screen.getByRole("button", { name: "Check all updates" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Apply update" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Apply update" }));
    await waitFor(() => expect(screen.getByText("Apply update?")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Apply update" }));
    await waitFor(() => expect(mockApi.applyUpdates).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Check app only" }));
    await waitFor(() => expect(mockApi.checkUpdates).toHaveBeenCalledTimes(2));
    fireEvent.click(screen.getByRole("button", { name: "Check browser cores" }));
    await waitFor(() => expect(mockApi.checkUpdates).toHaveBeenCalledTimes(3));
  });

  it("exercises ApiPanel mint, copy, revoke confirm, and MCP ping", async () => {
    wrap(<ApiPanel />);
    await waitFor(() => expect(screen.getByText("CLI")).toBeInTheDocument());

    fireEvent.change(screen.getByPlaceholderText(/Token name/i), { target: { value: "ci-bot" } });
    fireEvent.click(screen.getByRole("button", { name: "New token" }));
    await waitFor(() => expect(screen.getByText("numera_secret_token")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Copy" }));
    fireEvent.click(screen.getByRole("button", { name: "Copy command" }));
    fireEvent.click(screen.getByRole("button", { name: "Check MCP" }));
    await waitFor(() => expect(screen.getByText("Connected")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Revoke" }));
  });

  it("exercises CachePanel clean and rescan", async () => {
    mockApi.cleanCache.mockResolvedValue({ removed_items: 3, formatted_freed: "1.0 MB" });
    wrap(<CachePanel />);
    await waitFor(() => expect(screen.getByText("1.0 MB")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Clear storage" }));
    await waitFor(() => expect(mockApi.cleanCache).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Rescan" }));
    await waitFor(() => expect(mockApi.getCacheInventory).toHaveBeenCalled());
  });

  it("exercises CloakAcquisition review, consent, and download", async () => {
    mockApi.getCloakAcquisition.mockResolvedValue({
      available: true,
      installed: false,
      version: "1.2.3",
      offer_id: "cloak-1",
      reason: "Ready to acquire",
    });
    wrap(<CloakAcquisition />);
    fireEvent.click(screen.getByRole("button", { name: "Review offer" }));
    await waitFor(() => expect(screen.getByText(/1.2.3/)).toBeInTheDocument());
    fireEvent.click(screen.getByRole("checkbox"));
    fireEvent.click(screen.getByRole("button", { name: "Download CloakBrowser" }));
    await waitFor(() => expect(mockApi.runCloakAcquisition).toHaveBeenCalled());
  });

  it("exercises EnginesScraplingView tool selection, run, update check, repair", async () => {
    wrap(<EnginesScraplingView />);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: /stealthy_fetch/i })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /stealthy_fetch/i }));
    fireEvent.click(screen.getByRole("button", { name: "Run tool" }));
    await waitFor(() =>
      expect(mockApi.runScraplingTool).toHaveBeenCalledWith("stealthy_fetch", {}),
    );
    fireEvent.click(screen.getByRole("button", { name: "Check updates" }));
    await waitFor(() => expect(mockApi.checkScraplingUpdates).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Apply / Repair" }));
    await waitFor(() => expect(mockApi.applyScraplingUpdates).toHaveBeenCalled());
  });

  it("exercises ProxiesView tabs, add, check, rotate, bulk test, archive, assign", async () => {
    mockApi.addProxiesText.mockResolvedValue({ added: 1, total: 2 });
    mockApi.testProxies.mockResolvedValue({ tested: 1, ok: 1 });
    mockApi.exportProxies.mockResolvedValue({ count: 1, text: "10.0.0.1:1080" });
    URL.createObjectURL = vi.fn(() => "blob:mock");
    URL.revokeObjectURL = vi.fn();

    wrap(<ProxiesView />);
    await waitFor(() => expect(screen.getByText("Brussels")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Check proxy" }));
    await waitFor(() => expect(mockApi.testProxy).toHaveBeenCalledWith("px-1"));
    fireEvent.click(screen.getByRole("button", { name: "Rotate Brussels" }));
    await waitFor(() => expect(mockApi.rotateProxy).toHaveBeenCalledWith("px-1"));
    fireEvent.click(screen.getByRole("button", { name: "Auto-assign" }));
    await waitFor(() => expect(mockApi.assignProxies).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Export" }));
    await waitFor(() => expect(mockApi.exportProxies).toHaveBeenCalled());

    fireEvent.click(screen.getByLabelText("Select all proxies"));
    fireEvent.click(screen.getByRole("button", { name: /Test \(1\)/i }));
    await waitFor(() => expect(mockApi.testProxies).toHaveBeenCalled());
    fireEvent.click(screen.getAllByRole("button", { name: "Archive" })[1]);
    await waitFor(() => expect(mockApi.archiveProxies).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Errors" }));
    fireEvent.click(screen.getByRole("button", { name: "All proxies" }));
    fireEvent.click(screen.getByRole("button", { name: "Add Proxy" }));
    fireEvent.change(screen.getByPlaceholderText(/socks5:/i), {
      target: { value: "socks5://127.0.0.1:1080" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Add proxies" }));
    await waitFor(() => expect(mockApi.addProxiesText).toHaveBeenCalled());
  });

  it("exercises Titlebar buttons, CommandPalette search, AutomationView, and WorkflowsView", async () => {
    wrap(
      <>
        <Titlebar />
        <CommandPalette />
        <AutomationView />
        <WorkflowsView />
      </>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Toggle sidebar" }));
    fireEvent.click(screen.getByRole("button", { name: "Minimize window" }));
    fireEvent.click(screen.getByRole("button", { name: /Maximize|Restore window/i }));
    fireEvent.click(screen.getByRole("button", { name: "Close window" }));
    fireEvent.click(screen.getByRole("button", { name: "Open command palette" }));
    await waitFor(() =>
      expect(screen.getByPlaceholderText(/Search|Jump|command/i)).toBeInTheDocument(),
    );
    fireEvent.change(screen.getByPlaceholderText(/Search|Jump|command/i), {
      target: { value: "Proxies" },
    });
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.getByRole("button", { name: "Add schedule" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "Add schedule" }));
    await waitFor(() => expect(mockApi.createSchedule).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Run" }));
    await waitFor(() => expect(mockApi.runWorkflow).toHaveBeenCalled());
  });
});
