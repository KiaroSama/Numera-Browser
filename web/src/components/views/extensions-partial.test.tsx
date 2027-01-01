import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { RUNNING_PROFILE, SAMPLE_PROFILE } from "@/test/fixtures";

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
const added = { extensions: "/ext/one\n/ext/ublock" };

function mockBackend() {
  let records = [
    { ...SAMPLE_PROFILE },
    { ...RUNNING_PROFILE },
    { ...SAMPLE_PROFILE, id: "prof-3", name: "Third synthetic profile" },
  ];
  const failures = { mutation: "", refresh: false, read: false };
  mockApi.listProfiles.mockImplementation(async () => {
    if (failures.read || (failures.refresh && mockApi.updateProfile.mock.calls.length > 0)) {
      throw new Error("profile refresh unavailable");
    }
    return records.map((profile) => ({ ...profile }));
  });
  mockApi.updateProfile.mockImplementation(async (id, patch) => {
    if (id === failures.mutation) {
      throw new Error("profile update rejected");
    }
    const updated = { ...records.find((profile) => profile.id === id)!, ...patch };
    records = records.map((profile) => (profile.id === id ? updated : profile));
    return updated;
  });
  return failures;
}

async function openExtensions() {
  render(<NumeraApp />);
  await screen.findByText("Paypal BE");
  fireEvent.click(screen.getByRole("button", { name: "Extensions" }));
  return screen.findByRole("button", { name: "Apply to all profiles" });
}

describe("default extension batch reconciliation", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockApi.listProfiles.mockReset();
    mockApi.updateProfile.mockReset();
    window.localStorage.clear();
  });

  it("refreshes committed updates after a later failure and retries only missing profiles", async () => {
    const failures = mockBackend();
    const apply = await openExtensions();
    const reads = mockApi.listProfiles.mock.calls.length;
    failures.mutation = "prof-2";
    fireEvent.click(apply);

    const partial = await screen.findByText(
      /Applied default extensions to 1 profile\(s\).*profile update rejected/,
    );
    expect(partial).toBeInTheDocument();
    expect(mockApi.updateProfile.mock.calls).toEqual([
      ["prof-1", added],
      ["prof-2", added],
    ]);
    expect(mockApi.listProfiles).toHaveBeenCalledTimes(reads + 2);
    expect(apply).toBeEnabled();

    failures.mutation = "";
    fireEvent.click(apply);
    await screen.findByText("Applied default extensions to 2 profile(s).");
    expect(mockApi.updateProfile.mock.calls).toEqual([
      ["prof-1", added],
      ["prof-2", added],
      ["prof-2", added],
      ["prof-3", added],
    ]);
    expect(apply).toBeEnabled();

    fireEvent.click(apply);
    await screen.findByText("Applied default extensions to 0 profile(s).");
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(4);
  });

  it("preserves the first update error and stops before subsequent writes", async () => {
    const failures = mockBackend();
    const apply = await openExtensions();
    failures.mutation = "prof-1";
    fireEvent.click(apply);
    await screen.findByText(/profile update rejected/);
    expect(mockApi.updateProfile.mock.calls).toEqual([["prof-1", added]]);
    expect(apply).toBeEnabled();
  });

  it("reports both the partial mutation and failed reconciliation without retrying writes", async () => {
    const failures = mockBackend();
    const apply = await openExtensions();
    failures.mutation = "prof-2";
    failures.refresh = true;
    fireEvent.click(apply);
    await screen.findByText(
      /Applied default extensions to 1 profile\(s\).*profile update rejected.*profile refresh unavailable/,
    );
    expect(mockApi.updateProfile.mock.calls).toEqual([
      ["prof-1", added],
      ["prof-2", added],
    ]);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Refresh profiles" })).toBeEnabled(),
    );
    expect(screen.queryByRole("button", { name: "Apply to all profiles" })).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Refresh profiles" }));
    await screen.findByText("profile refresh unavailable");
    expect(screen.getByRole("button", { name: "Refresh profiles" })).toBeEnabled();
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(2);

    failures.refresh = false;
    fireEvent.click(screen.getByRole("button", { name: "Refresh profiles" }));
    const retry = await screen.findByRole("button", { name: "Apply to all profiles" });
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(2);
    failures.mutation = "";
    fireEvent.click(retry);
    await screen.findByText("Applied default extensions to 2 profile(s).");
    expect(mockApi.updateProfile.mock.calls.map(([id]) => id)).toEqual([
      "prof-1",
      "prof-2",
      "prof-2",
      "prof-3",
    ]);
  });

  it("reports a successful mutation count even when refreshing fails", async () => {
    const failures = mockBackend();
    const apply = await openExtensions();
    failures.refresh = true;
    fireEvent.click(apply);
    await screen.findByText(
      /Applied default extensions to 3 profile\(s\).*profile refresh unavailable/,
    );
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(3);
    expect(screen.getByRole("button", { name: "Refresh profiles" })).toBeEnabled();
  });

  it("re-reads authoritative profiles after navigation and refuses writes on a read failure", async () => {
    const failures = mockBackend();
    const apply = await openExtensions();
    failures.mutation = "prof-2";
    failures.refresh = true;
    fireEvent.click(apply);
    await screen.findByText(
      /Applied default extensions to 1 profile\(s\).*profile update rejected.*profile refresh unavailable/,
    );
    expect(mockApi.updateProfile.mock.calls.map(([id]) => id)).toEqual(["prof-1", "prof-2"]);

    // The AppProvider still holds its startup list when the post-mutation read failed.
    // Navigate away so the local refresh state is discarded.
    fireEvent.click(screen.getByRole("button", { name: "All profiles" }));
    await screen.findByText("Paypal BE");
    fireEvent.click(screen.getByRole("button", { name: "Extensions" }));
    const retry = await screen.findByRole("button", { name: "Apply to all profiles" });

    failures.refresh = false;
    failures.read = true;
    failures.mutation = "";
    fireEvent.click(retry);
    await screen.findByText(/Could not read current profiles: profile refresh unavailable/);
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(2);
    expect(retry).toBeEnabled();

    failures.read = false;
    fireEvent.click(retry);
    await screen.findByText("Applied default extensions to 2 profile(s).");
    expect(mockApi.updateProfile.mock.calls.map(([id]) => id)).toEqual([
      "prof-1",
      "prof-2",
      "prof-2",
      "prof-3",
    ]);
  });
  it("applies only to the latest returned profile list, not stale displayed profiles", async () => {
    mockBackend();
    const apply = await openExtensions();
    mockApi.listProfiles.mockResolvedValueOnce([RUNNING_PROFILE]);
    fireEvent.click(apply);
    await screen.findByText("Applied default extensions to 1 profile(s).");
    expect(mockApi.updateProfile.mock.calls).toEqual([["prof-2", added]]);

    mockApi.listProfiles.mockResolvedValueOnce([]);
    fireEvent.click(apply);
    await screen.findByText("Applied default extensions to 0 profile(s).");
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(1);
  });
});
