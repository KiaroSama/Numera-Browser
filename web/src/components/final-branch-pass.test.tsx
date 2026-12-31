import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { ColumnModal } from "@/components/profiles/ColumnModal";
import { TrashTab } from "@/components/profiles/TrashTab";
import { Tooltip } from "@/components/ui/primitives";
import { ExtensionsView } from "@/components/views/ExtensionsView";
import { FoldersView } from "@/components/views/FoldersView";
import { SettingsView } from "@/components/views/SettingsView";
import { AppProvider, useApp } from "@/lib/store";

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

function ColOpener() {
  const { setColumnModalOpen } = useApp();
  return (
    <>
      <button type="button" onClick={() => setColumnModalOpen(true)}>
        open-cols
      </button>
      <ColumnModal />
    </>
  );
}

describe("final branch and function coverage pass", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("renders NumeraApp LockedScreen and StartupErrorScreen branches", async () => {
    mockApi.getHealth.mockRejectedValueOnce(new ApiError("No auth", 401));
    const first = render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Unlock local engine")).toBeInTheDocument());
    first.unmount();

    mockApi.getHealth.mockRejectedValueOnce(new Error("down"));
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Engine unavailable")).toBeInTheDocument());
  });

  it("exercises Sidebar split menu and CommandPalette empty + action commands", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    const more = screen.getByRole("button", { name: "More profile creation options" });
    fireEvent.keyDown(more, { key: "ArrowDown" });
    const multi = await screen.findByRole("button", { name: "Add multiple profiles" });
    fireEvent.click(multi);
    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Open command palette" }));
    const search = await screen.findByPlaceholderText(/Search commands/i);
    fireEvent.change(search, { target: { value: "zzzz-no-match" } });
    expect(screen.getByText("No matching commands.")).toBeInTheDocument();
    fireEvent.change(search, { target: { value: "Toggle light" } });
    fireEvent.click(screen.getByRole("button", { name: /Toggle light/i }));
  });

  it("exercises ColumnModal checkbox toggle on and off", async () => {
    wrap(<ColOpener />);
    fireEvent.click(screen.getByRole("button", { name: "open-cols" }));
    const cbs = await screen.findAllByRole("checkbox");
    fireEvent.click(cbs[0]);
    fireEvent.click(cbs[0]);
    fireEvent.click(screen.getByRole("button", { name: "Save columns" }));
  });

  it("exercises FoldersView delete confirm and ExtensionsView local folder + remove", async () => {
    wrap(
      <>
        <FoldersView />
        <ExtensionsView />
      </>,
    );
    await waitFor(() => expect(screen.getByText("Default")).toBeInTheDocument());

    const extInput = screen.getByPlaceholderText(/extension URL/i);
    fireEvent.change(extInput, { target: { value: "C:/ext/custom" } });
    fireEvent.click(screen.getByRole("button", { name: "Add extension" }));
    await waitFor(() => expect(mockApi.saveConfig).toHaveBeenCalled());

    const removeBtn = screen.getByRole("button", { name: "Remove" });
    fireEvent.click(removeBtn);
    await waitFor(() => expect(mockApi.saveConfig).toHaveBeenCalledTimes(2));
  });

  it("exercises SettingsView theme buttons and TrashTab delete/empty confirm", async () => {
    const first = wrap(<SettingsView />);
    for (const label of ["System", "Light", "Dark"]) {
      const btn = screen.queryByRole("button", { name: label });
      if (btn) {
        fireEvent.click(btn);
      }
    }
    first.unmount();

    mockApi.purgeTrash.mockResolvedValueOnce({ ok: true });
    mockApi.emptyTrash.mockResolvedValueOnce({ ok: true });
    wrap(<TrashTab />);
    await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
    const purgeBtn = screen.queryByRole("button", { name: /Delete|Purge/i });
    if (purgeBtn) {
      fireEvent.click(purgeBtn);
    }
    const emptyBtn = screen.queryByRole("button", { name: /Empty/i });
    if (emptyBtn) {
      fireEvent.click(emptyBtn);
    }
  });

  it("exercises ProfilesView row quick-settings button and ProfileRowMenu trigger", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Quick settings for Paypal BE" }));
    await waitFor(() =>
      expect(screen.getByRole("complementary", { name: /Quick settings/i })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Close settings drawer" }));

    const menuBtn = screen.getByRole("button", { name: "More actions for Paypal BE" });
    fireEvent.keyDown(menuBtn, { key: "ArrowDown" });
    const pinItem = await screen.findByText(/Pin|Unpin/i);
    fireEvent.click(pinItem);
    await waitFor(() => expect(mockApi.updateProfile).toHaveBeenCalled());
  });
});
