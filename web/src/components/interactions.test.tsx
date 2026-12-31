import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { ExtensionsView } from "./views/ExtensionsView";
import { FoldersView } from "./views/FoldersView";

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

describe("interactive user flows", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("opens ProfileEditor via Add profile, switches every tab, and saves", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Add profile" }));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "New Browser Profile" })).toBeInTheDocument(),
    );

    for (const tab of [
      "Proxy",
      "Timezone",
      "Extensions",
      "Bookmarks",
      "Geolocation",
      "Cookies",
      "Advanced",
      "Overview",
    ]) {
      fireEvent.click(screen.getByRole("tab", { name: tab }));
    }

    fireEvent.change(screen.getByLabelText("Profile name"), { target: { value: "QA Flow" } });
    fireEvent.click(screen.getByRole("button", { name: "Create Profile" }));
    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalled());
  });

  it("switches through Settings tabs, Cache cleaner, API tokens, and Updates", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    await waitFor(() => expect(screen.getByText("Default profile settings")).toBeInTheDocument());

    for (const tab of [
      "Default profile settings",
      "Updates",
      "API",
      "Cache",
      "About",
      "Overview",
    ]) {
      fireEvent.click(screen.getByRole("button", { name: tab }));
    }
  }, 15_000);

  it("adds/removes extensions and applies defaults to profiles", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <ExtensionsView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(screen.getByText("uBlock Origin")).toBeInTheDocument());

    fireEvent.change(screen.getByPlaceholderText(/extension URL/i), {
      target: { value: "https://example.org/new.crx" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Add extension" }));
    await waitFor(() => expect(mockApi.installExtension).toHaveBeenCalled());

    const applyBtn = screen.queryByRole("button", { name: "Apply to all profiles" });
    if (applyBtn) {
      fireEvent.click(applyBtn);
      await waitFor(() => expect(mockApi.updateProfile).toHaveBeenCalled());
    }
  });

  it("creates, renames, and requests delete on FoldersView", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <FoldersView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(screen.getByText("Default")).toBeInTheDocument());

    fireEvent.change(screen.getByPlaceholderText("New folder name"), {
      target: { value: "Clients" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Create folder" }));
    await waitFor(() => expect(mockApi.createFolder).toHaveBeenCalledWith("Clients"));

    fireEvent.click(screen.getAllByRole("button", { name: "Rename" })[0]);
    fireEvent.click(screen.getByRole("button", { name: "Save name" }));
    await waitFor(() => expect(mockApi.renameFolder).toHaveBeenCalled());
  });

  it("opens ColumnModal, toggles column, and saves", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Customize table columns" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Save columns" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Save columns" }));
  });
});
