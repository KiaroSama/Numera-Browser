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

  it.each([
    {
      label: "all moved",
      outcome: { removed: ["prof-1", "prof-2"], missing: [], failed: [], trashed: true },
      message: "Moved 2 profile(s) to Trash.",
      warning: false,
    },
    {
      label: "partial failure",
      outcome: {
        removed: ["prof-1"],
        missing: [],
        failed: [{ id: "prof-2", error: "Profile busy" }],
        trashed: true,
      },
      message: "Moved 1 profile(s) to Trash; 0 missing, 1 failed.",
      warning: true,
    },
    {
      label: "all missing",
      outcome: { removed: [], missing: ["prof-1", "prof-2"], failed: [], trashed: true },
      message: "Moved 0 profile(s) to Trash; 2 missing, 0 failed.",
      warning: true,
    },
    {
      label: "all failed",
      outcome: {
        removed: [],
        missing: [],
        failed: [
          { id: "prof-1", error: "Profile busy" },
          { id: "prof-2", error: "Profile busy" },
        ],
        trashed: true,
      },
      message: "Moved 0 profile(s) to Trash; 0 missing, 2 failed.",
      warning: true,
    },
  ])("reports bulk delete outcome: $label", async ({ outcome, message, warning }) => {
    mockApi.deleteProfilesBulk.mockResolvedValueOnce(outcome);
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByLabelText("Select all profiles"));
    await waitFor(() =>
      expect(screen.getByRole("region", { name: "Bulk profile actions" })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await waitFor(() => expect(screen.getByRole("dialog")).toBeInTheDocument());
    const profileReads = mockApi.listProfiles.mock.calls.length;
    const trashReads = mockApi.listTrash.mock.calls.length;
    fireEvent.click(screen.getByRole("button", { name: "Move to Trash" }));
    const toast = await screen.findByText(message);
    expect(mockApi.deleteProfilesBulk).toHaveBeenCalledExactlyOnceWith(
      expect.arrayContaining(["prof-1", "prof-2"]),
      false,
    );
    expect(mockApi.listProfiles).toHaveBeenCalledTimes(profileReads + 1);
    expect(mockApi.listTrash).toHaveBeenCalledTimes(trashReads + 1);
    expect(screen.queryByRole("region", { name: "Bulk profile actions" })).not.toBeInTheDocument();
    if (warning) {
      expect(toast.parentElement).toHaveClass("border-danger/50");
      expect(screen.queryByText("Moved 2 profile(s) to Trash.")).not.toBeInTheDocument();
    } else {
      expect(toast.parentElement).not.toHaveClass("border-danger/50");
    }
  });
});
