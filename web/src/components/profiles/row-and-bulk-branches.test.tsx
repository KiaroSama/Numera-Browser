import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";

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

describe("ProfilesView bulk apply, errors, and confirm flows", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("applies BulkEditDialog folder and tags updates and triggers bulk errors", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByLabelText("Select all profiles"));
    await waitFor(() =>
      expect(screen.getByRole("region", { name: "Bulk profile actions" })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Add to folder" }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Apply/i })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
    await waitFor(() => expect(mockApi.bulkUpdateProfiles).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Edit tags" }));
    const input = await screen.findByRole("textbox");
    fireEvent.change(input, { target: { value: "vip,qa" } });
    fireEvent.click(screen.getByRole("button", { name: /Apply/i }));
    await waitFor(() => expect(mockApi.bulkUpdateProfiles).toHaveBeenCalledTimes(2));

    fireEvent.click(screen.getByRole("button", { name: "Clone" }));
    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalled());

    mockApi.fleetSync.mockRejectedValueOnce(new Error("sync fail"));
    fireEvent.click(screen.getByRole("button", { name: "Run profile" }));
    await waitFor(() => expect(mockApi.fleetSync).toHaveBeenCalled());
  });

  it("opens bulk delete confirm dialog and confirms deletion", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByLabelText("Select all profiles"));
    await waitFor(() =>
      expect(screen.getByRole("region", { name: "Bulk profile actions" })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await waitFor(() => expect(screen.getByRole("dialog")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Move to Trash" }));
    await waitFor(() => expect(mockApi.deleteProfilesBulk).toHaveBeenCalled());
  });
});
