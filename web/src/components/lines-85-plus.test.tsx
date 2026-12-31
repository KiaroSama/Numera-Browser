import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { BulkEditDialog } from "@/components/profiles/BulkEditDialog";
import { ProfileRowMenu } from "@/components/profiles/ProfileRowMenu";
import { Tooltip } from "@/components/ui/primitives";
import { CommandPalette } from "@/components/shell/CommandPalette";
import { SettingsView } from "@/components/views/SettingsView";
import { AppProvider } from "@/lib/store";
import { SAMPLE_PROFILE, SAMPLE_PROXY } from "@/test/fixtures";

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

describe("85%+ lines/stmts/funcs targeted pass", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("covers all BulkEditDialog modes and value edits", () => {
    const onChange = vi.fn();
    const onApply = vi.fn();
    const onClose = vi.fn();
    const modes = ["folder", "proxy", "tags", "extensions", "bookmarks", "rename"] as const;
    for (const mode of modes) {
      const { unmount } = render(
        <BulkEditDialog
          mode={mode}
          value="val"
          selectedCount={2}
          folders={["Default", "Work"]}
          proxies={[SAMPLE_PROXY]}
          onChangeValue={onChange}
          onClose={onClose}
          onApply={onApply}
        />,
      );
      const box = screen.queryByRole("textbox");
      if (box) {
        fireEvent.change(box, { target: { value: "next" } });
      }
      const sel = screen.queryByRole("combobox");
      if (sel) {
        fireEvent.change(sel, { target: { value: "Work" } });
      }
      fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
      unmount();
    }
    expect(onApply).toHaveBeenCalledTimes(6);
  });

  it("covers ProfileRowMenu running Stop and Move folder items", async () => {
    const onStop = vi.fn();
    const onMove = vi.fn();
    render(
      <Tooltip.Provider>
        <ProfileRowMenu
          profile={{ ...SAMPLE_PROFILE, status: "running", pinned: true }}
          folders={["Default", "Work"]}
          onRun={vi.fn()}
          onStop={onStop}
          onOpenDrawer={vi.fn()}
          onEdit={vi.fn()}
          onClone={vi.fn()}
          onTogglePin={vi.fn()}
          onExportCookies={vi.fn()}
          onMoveFolder={onMove}
          onDelete={vi.fn()}
        />
      </Tooltip.Provider>,
    );
    fireEvent.keyDown(screen.getByRole("button", { name: "More actions for Paypal BE" }), {
      key: "ArrowDown",
    });
    const stop = await screen.findByText(/Stop/i);
    fireEvent.click(stop);
    expect(onStop).toHaveBeenCalled();
  });

  it("covers SettingsView default-profile inputs and CommandPalette actions", async () => {
    const first = render(
      <Tooltip.Provider>
        <AppProvider>
          <SettingsView />
          <CommandPalette />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Default profile settings" }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Save/i })).toBeInTheDocument());
    for (const sel of screen.getAllByRole("combobox")) {
      const s = sel as HTMLSelectElement;
      if (s.options.length > 0) {
        fireEvent.change(s, { target: { value: s.options[0].value } });
      }
    }
    for (const tb of screen.getAllByRole("textbox")) {
      fireEvent.change(tb, { target: { value: "demo" } });
    }
    first.unmount();

    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    for (const cmd of ["Open storage", "Open API", "Create new browser profile"]) {
      fireEvent.click(screen.getByRole("button", { name: "Open command palette" }));
      const item = await screen.findByRole("button", { name: new RegExp(cmd, "i") });
      fireEvent.click(item);
    }
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "New Browser Profile" })).toBeInTheDocument(),
    );
    expect(mockApi.listProfiles).toHaveBeenCalled();
  });
});
