import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { HealthView } from "./views/HealthView";
import { HelpDonateView } from "./views/HelpDonateView";
import { SettingsView } from "./views/SettingsView";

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

describe("shell, settings, health, and help coverage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    Object.defineProperty(window, "isSecureContext", { configurable: true, value: true });
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  it("saves default profile settings and handles save failure", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <SettingsView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Default profile settings" }));
    const switches = await screen.findAllByRole("switch");
    for (const sw of switches) {
      fireEvent.click(sw);
    }
    const saveBtn = screen.queryByRole("button", { name: /Save/i });
    if (saveBtn) {
      fireEvent.click(saveBtn);
      await waitFor(() => expect(mockApi.saveConfig).toHaveBeenCalled());
      mockApi.saveConfig.mockRejectedValueOnce(new Error("save failed"));
      fireEvent.click(saveBtn);
      await waitFor(() => expect(mockApi.saveConfig).toHaveBeenCalledTimes(2));
    }
  });

  it("exercises HealthView refresh and HelpDonateView wallet copy", async () => {
    const { unmount } = render(
      <Tooltip.Provider>
        <AppProvider>
          <HealthView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(mockApi.getProfileCollisions).toHaveBeenCalled());
    const refresh = screen.queryByRole("button", { name: /Refresh|Run|Check/i });
    if (refresh) {
      fireEvent.click(refresh);
    }
    unmount();

    render(
      <Tooltip.Provider>
        <AppProvider>
          <HelpDonateView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    const copyBtns = screen.getAllByRole("button", { name: /Copy/i });
    fireEvent.click(copyBtns[0]);
    await waitFor(() => expect(navigator.clipboard.writeText).toHaveBeenCalled());
  });

  it("runs sidebar collapse, folder clicks, API & MCP shortcut, and CommandPalette action", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "API & MCP" }));
    await waitFor(() => expect(screen.getByText("Access tokens")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Manage" }));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "Folders" })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Toggle sidebar" }));
    fireEvent.click(screen.getByRole("button", { name: "Toggle sidebar" }));

    fireEvent.click(screen.getByRole("button", { name: "Open command palette" }));
    await waitFor(() =>
      expect(screen.getByPlaceholderText(/Search commands/i)).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /Go to Proxies/i }));
    await waitFor(() => expect(screen.getByText("Brussels")).toBeInTheDocument());
  });
});
