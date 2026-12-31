import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { EditorAdvancedTab } from "@/components/editor/EditorAdvancedTab";
import {
  EditorBookmarksTab,
  EditorExtensionsTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "@/components/editor/EditorTabs";
import { Tooltip } from "@/components/ui/primitives";
import { FoldersView } from "@/components/views/FoldersView";
import { ProxiesView } from "@/components/views/ProxiesView";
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

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

describe("editor, folders, proxies, and row menu deep pass", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("changes every control across EditorTabs and EditorAdvancedTab", () => {
    const update = vi.fn();
    wrap(
      <>
        <EditorOverviewTab draft={SAMPLE_PROFILE} update={update} />
        <EditorProxyTab draft={SAMPLE_PROFILE} update={update} />
        <EditorTimezoneTab draft={SAMPLE_PROFILE} update={update} />
        <EditorExtensionsTab draft={SAMPLE_PROFILE} update={update} />
        <EditorBookmarksTab draft={SAMPLE_PROFILE} update={update} />
        <EditorGeolocationTab draft={SAMPLE_PROFILE} update={update} />
        <EditorAdvancedTab draft={SAMPLE_PROFILE} update={update} />
      </>,
    );

    for (const sel of screen.getAllByRole("combobox")) {
      const select = sel as HTMLSelectElement;
      if (select.options.length > 1) {
        fireEvent.change(select, { target: { value: select.options[1].value } });
      }
    }
    for (const box of screen.getAllByRole("textbox")) {
      fireEvent.change(box, { target: { value: "demo" } });
    }
    for (const num of screen.getAllByRole("spinbutton")) {
      fireEvent.change(num, { target: { value: "4" } });
    }
    for (const cb of screen.queryAllByRole("checkbox")) {
      fireEvent.click(cb);
    }
    for (const rd of screen.getAllByRole("radio")) {
      fireEvent.click(rd);
    }
    expect(update).toHaveBeenCalled();
  });

  it("exercises FoldersView create/rename/delete error branches", async () => {
    mockApi.createFolder.mockRejectedValueOnce(new Error("cf fail"));
    mockApi.renameFolder.mockRejectedValueOnce(new Error("rf fail"));
    mockApi.deleteFolder.mockRejectedValueOnce(new Error("df fail"));
    wrap(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Manage" }));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "Folders" })).toBeInTheDocument(),
    );

    fireEvent.change(screen.getByPlaceholderText("New folder name"), { target: { value: "X" } });
    fireEvent.click(screen.getByRole("button", { name: "Create folder" }));
    await waitFor(() => expect(mockApi.createFolder).toHaveBeenCalled());

    fireEvent.click(screen.getAllByRole("button", { name: "Rename" })[0]);
    fireEvent.click(screen.getByRole("button", { name: "Save name" }));
    await waitFor(() => expect(mockApi.renameFolder).toHaveBeenCalled());
    const cancel = screen.queryByRole("button", { name: "Cancel" });
    if (cancel) {
      fireEvent.click(cancel);
    }

    fireEvent.click(screen.getAllByRole("button", { name: "Delete" })[0]);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Delete folder" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Delete folder" }));
    await waitFor(() => expect(mockApi.deleteFolder).toHaveBeenCalled());
  });

  it("exercises FoldersView standalone empty & dialog cancel", async () => {
    mockApi.getConfig.mockResolvedValueOnce({ folders: ["Alpha"] });
    wrap(<FoldersView />);
    await waitFor(() => expect(screen.getByText("Alpha")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Rename" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  });

  it("exercises ProxiesView archive restore and bulk delete confirm", async () => {
    mockApi.listProxies.mockResolvedValue([
      { ...SAMPLE_PROXY, id: "px-1", archived: false, status: "failed" },
      { ...SAMPLE_PROXY, id: "px-2", label: "Archived EU", archived: true },
    ]);
    wrap(<ProxiesView />);
    await waitFor(() => expect(screen.getByText("Brussels")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Errors" }));
    expect(screen.getByText("Failed")).toBeInTheDocument();

    fireEvent.click(screen.getAllByRole("button", { name: "Archive" })[0]);
    await waitFor(() => expect(screen.getByText("Archived EU")).toBeInTheDocument());
    fireEvent.click(screen.getByLabelText("Select all proxies"));
    fireEvent.click(screen.getByRole("button", { name: "Restore" }));
    await waitFor(() => expect(mockApi.archiveProxies).toHaveBeenCalledWith(["px-2"], false));
  });

  it("exercises ProfileRowMenu Edit, Clone, and Delete items inside NumeraApp", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.keyDown(screen.getByRole("button", { name: "More actions for Paypal BE" }), {
      key: "ArrowDown",
    });
    fireEvent.click(await screen.findByText("Clone"));
    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalled());

    fireEvent.keyDown(screen.getByRole("button", { name: "More actions for Paypal BE" }), {
      key: "ArrowDown",
    });
    fireEvent.click(await screen.findByText(/Move to Trash|Delete/i));
    await waitFor(() => expect(mockApi.deleteProfile).toHaveBeenCalled());
  });
});
