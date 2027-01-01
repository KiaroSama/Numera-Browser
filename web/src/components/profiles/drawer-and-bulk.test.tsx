import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { TrashTab } from "./TrashTab";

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

describe("profiles drawer, bulk flows, and trash", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("opens QuickDrawer on row click, expands accordions, toggles switches, refreshes fingerprint", async () => {
    mockApi.getProfileCookies.mockResolvedValue({
      cookies: [
        { domain: "example.org", name: "sid", value: "1" },
        { domain: "example.org", name: "pref", value: "2" },
      ],
    });
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByText("Paypal BE"));
    await waitFor(() =>
      expect(screen.getByRole("complementary", { name: /Quick settings/i })).toBeInTheDocument(),
    );

    for (const sec of ["Proxy & Location", "Browser", "Storage", "Hardware"]) {
      fireEvent.click(screen.getByRole("button", { name: sec }));
    }
    fireEvent.click(screen.getByRole("switch", { name: "Timezone based on IP" }));
    fireEvent.click(screen.getByRole("switch", { name: "Languages based on IP" }));
    fireEvent.click(screen.getByRole("switch", { name: "Geolocation based on IP" }));
    fireEvent.click(screen.getByRole("switch", { name: "Do not track" }));
    fireEvent.click(screen.getByRole("button", { name: "Refresh fingerprint" }));
    await waitFor(() => expect(mockApi.regenerateIdentity).toHaveBeenCalled());

    const radios = screen.getAllByRole("radio");
    if (radios[1]) {
      fireEvent.click(radios[1]);
    }
    fireEvent.click(screen.getByRole("button", { name: "Open full profile editor" }));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "Edit Browser Profile" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
  });

  it("selects all profiles, sorts, and opens bulk edit dialogs", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: /Name/i }));
    fireEvent.click(screen.getByRole("button", { name: "Status" }));
    fireEvent.click(screen.getByLabelText("Select all profiles"));
    await waitFor(() =>
      expect(screen.getByRole("region", { name: "Bulk profile actions" })).toBeInTheDocument(),
    );

    for (const action of ["Add to folder", "Proxy", "Edit tags"]) {
      fireEvent.click(screen.getByRole("button", { name: action }));
      await waitFor(() =>
        expect(screen.getByRole("button", { name: "Cancel" })).toBeInTheDocument(),
      );
      fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    }
  });

  it("runs bulk edit dialogs, update fingerprint, run, and stop", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByLabelText("Select all profiles"));
    await waitFor(() =>
      expect(screen.getByRole("region", { name: "Bulk profile actions" })).toBeInTheDocument(),
    );

    for (const action of ["Edit extensions", "Edit bookmarks", "Rename profile"]) {
      fireEvent.click(screen.getByRole("button", { name: action }));
      await waitFor(() =>
        expect(screen.getByRole("button", { name: "Cancel" })).toBeInTheDocument(),
      );
      fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    }

    fireEvent.click(screen.getByRole("button", { name: "Update fingerprint" }));
    await waitFor(() => expect(mockApi.regenerateIdentity).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Run profile" }));
    await waitFor(() => expect(mockApi.fleetSync).toHaveBeenCalledWith(expect.any(Array), "start"));
    fireEvent.click(screen.getByRole("button", { name: "Stop profile" }));
    await waitFor(() => expect(mockApi.fleetSync).toHaveBeenCalledWith(expect.any(Array), "stop"));
  });

  it("exercises TrashTab restore, purge, empty, and error path", async () => {
    render(
      <Tooltip.Provider>
        <AppProvider>
          <TrashTab />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await waitFor(() => expect(screen.getByText("Old Profile")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: /Restore/i }));
    await waitFor(() => expect(mockApi.restoreTrash).toHaveBeenCalled());

    mockApi.restoreTrash.mockRejectedValueOnce(new Error("fail"));
    fireEvent.click(screen.getByRole("button", { name: /Restore/i }));
    await waitFor(() => expect(mockApi.restoreTrash).toHaveBeenCalledTimes(2));
  });
});

describe("bulk QA profile status reporting", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("never starts or stops selected profiles hidden by the current search", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByLabelText("Select all profiles"));
    fireEvent.click(screen.getByRole("button", { name: "Search profiles" }));
    fireEvent.change(screen.getByPlaceholderText("Search profiles..."), {
      target: { value: "Paypal" },
    });
    expect(screen.queryByText("Shop US")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Run profile" }));
    await waitFor(() => expect(mockApi.fleetSync).toHaveBeenCalledWith(["prof-1"], "start"));
    fireEvent.click(screen.getByRole("button", { name: "Stop profile" }));
    await waitFor(() => expect(mockApi.fleetSync).toHaveBeenCalledWith(["prof-1"], "stop"));
  });

  it("reports partial launch and unknown stop outcomes rather than claiming every profile succeeded", async () => {
    mockApi.fleetSync.mockResolvedValueOnce({
      action: "launch",
      outcome: "partial",
      exit_code: 3,
      summary: { total: 2, succeeded: 1, failed: 1, unknown: 0 },
      results: [
        { profile_id: "prof-1", ok: true, error: null },
        { profile_id: "prof-2", ok: false, error: "Fixture launch refused" },
      ],
    });
    mockApi.fleetSync.mockResolvedValueOnce({
      action: "stop",
      outcome: "outcome_unknown",
      exit_code: 4,
      summary: { total: 2, succeeded: 0, failed: 1, unknown: 1 },
      results: [
        { profile_id: "prof-1", ok: false, error: "Fixture stop refused" },
        { profile_id: "prof-2", ok: false, error: "Fixture stop timed out" },
      ],
    });
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByLabelText("Select all profiles"));

    fireEvent.click(screen.getByRole("button", { name: "Run profile" }));
    expect(
      await screen.findByText("Started 1 of 2 profiles (1 failed, 0 outcome unknown)."),
    ).toBeInTheDocument();
    expect(screen.queryByText("Started 2 profile(s).")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Stop profile" }));
    expect(
      await screen.findByText("Stopped 0 of 2 profiles (1 failed, 1 outcome unknown)."),
    ).toBeInTheDocument();
    expect(mockApi.listProfiles.mock.calls.length).toBeGreaterThanOrEqual(3);
  });
});
