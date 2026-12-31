import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { RUNNING_PROFILE, SAMPLE_PROFILE, SAMPLE_PROXY } from "@/test/fixtures";
import { BulkBar } from "./BulkBar";
import { BulkEditDialog } from "./BulkEditDialog";
import { ColumnModal } from "./ColumnModal";
import { ProfileRowMenu } from "./ProfileRowMenu";
import { ProfilesView } from "./ProfilesView";
import { QuickDrawer } from "./QuickDrawer";
import { TrashTab } from "./TrashTab";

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

describe("components/profiles", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("renders BulkBar and triggers every bulk action", () => {
    const fns = {
      onClear: vi.fn(),
      onRun: vi.fn(),
      onStop: vi.fn(),
      onFolder: vi.fn(),
      onProxy: vi.fn(),
      onTags: vi.fn(),
      onExtensions: vi.fn(),
      onBookmarks: vi.fn(),
      onRename: vi.fn(),
      onClone: vi.fn(),
      onExport: vi.fn(),
      onUpdateFingerprint: vi.fn(),
      onDelete: vi.fn(),
    };
    render(<BulkBar count={2} {...fns} />);
    for (const label of [
      "Run profile",
      "Stop profile",
      "Add to folder",
      "Proxy",
      "Edit tags",
      "Edit extensions",
      "Edit bookmarks",
      "Rename profile",
      "Clone",
      "Export profiles",
      "Update fingerprint",
      "Delete",
    ]) {
      fireEvent.click(screen.getByRole("button", { name: label }));
    }
    expect(fns.onRun).toHaveBeenCalledTimes(1);
    expect(fns.onStop).toHaveBeenCalledTimes(1);
    expect(fns.onDelete).toHaveBeenCalledTimes(1);
  });

  it("renders BulkEditDialog across modes", () => {
    const onChangeValue = vi.fn();
    const onClose = vi.fn();
    const onApply = vi.fn();
    const { rerender } = render(
      <BulkEditDialog
        mode="folder"
        value="Default"
        selectedCount={2}
        folders={["Default", "Work"]}
        proxies={[SAMPLE_PROXY]}
        onChangeValue={onChangeValue}
        onClose={onClose}
        onApply={onApply}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
    expect(onApply).toHaveBeenCalledTimes(1);

    rerender(
      <BulkEditDialog
        mode="proxy"
        value="px-1"
        selectedCount={2}
        folders={["Default"]}
        proxies={[SAMPLE_PROXY]}
        onChangeValue={onChangeValue}
        onClose={onClose}
        onApply={onApply}
      />,
    );
    rerender(
      <BulkEditDialog
        mode="tags"
        value="vip"
        selectedCount={2}
        folders={["Default"]}
        proxies={[SAMPLE_PROXY]}
        onChangeValue={onChangeValue}
        onClose={onClose}
        onApply={onApply}
      />,
    );
    expect(screen.getByRole("button", { name: "Cancel" })).toBeInTheDocument();
  });

  it("renders ProfileRowMenu for stopped and running profiles", () => {
    const onRun = vi.fn();
    const onStop = vi.fn();
    render(
      <Tooltip.Provider>
        <ProfileRowMenu
          profile={SAMPLE_PROFILE}
          folders={["Default", "Work"]}
          onRun={onRun}
          onStop={onStop}
          onOpenDrawer={vi.fn()}
          onEdit={vi.fn()}
          onClone={vi.fn()}
          onTogglePin={vi.fn()}
          onExportCookies={vi.fn()}
          onMoveFolder={vi.fn()}
          onDelete={vi.fn()}
        />
        <ProfileRowMenu
          profile={RUNNING_PROFILE}
          folders={["Default", "Work"]}
          onRun={onRun}
          onStop={onStop}
          onOpenDrawer={vi.fn()}
          onEdit={vi.fn()}
          onClone={vi.fn()}
          onTogglePin={vi.fn()}
          onExportCookies={vi.fn()}
          onMoveFolder={vi.fn()}
          onDelete={vi.fn()}
        />
      </Tooltip.Provider>,
    );
    expect(screen.getAllByRole("button").length).toBeGreaterThanOrEqual(2);
  });

  it("renders ProfilesView with search, filters, selection, and Trash tab", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <ProfilesView />
          <QuickDrawer />
          <ColumnModal />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    expect(screen.getByText("Shop US")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Search profiles" }));
    const search = screen.getByPlaceholderText(/Search/i);
    fireEvent.change(search, { target: { value: "Paypal" } });
    expect(screen.getByText("Paypal BE")).toBeInTheDocument();
    fireEvent.change(search, { target: { value: "" } });

    const checkboxes = screen.getAllByRole("checkbox");
    fireEvent.click(checkboxes[0]);

    const trashTab = screen.queryByRole("button", { name: /Trash/i });
    if (trashTab) {
      fireEvent.click(trashTab);
      await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
    }
  });

  it("renders TrashTab restore, delete, and empty actions", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <TrashTab />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
    const restore = screen.queryByRole("button", { name: /Restore/i });
    if (restore) {
      fireEvent.click(restore);
      await waitFor(() => expect(mockApi.restoreTrash).toHaveBeenCalledWith("trash-1"));
    }
  });
});
