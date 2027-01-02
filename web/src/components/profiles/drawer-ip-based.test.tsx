import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { SAMPLE_PROFILE, RUNNING_PROFILE } from "@/test/fixtures";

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

describe("QuickDrawer IP-based settings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    mockApi.listProfiles.mockReset().mockResolvedValue([SAMPLE_PROFILE, RUNNING_PROFILE]);
    mockApi.updateProfile.mockReset().mockResolvedValue(SAMPLE_PROFILE);
  });

  it("blocks competing replacements until the PATCH and authoritative refresh finish", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByText("Paypal BE"));
    fireEvent.click(screen.getByRole("button", { name: "Proxy & Location" }));
    const timezone = screen.getByRole("switch", { name: "Timezone based on IP" });
    const languages = screen.getByRole("switch", { name: "Languages based on IP" });
    const geo = screen.getByRole("switch", { name: "Geolocation based on IP" });
    let finishPatch!: (profile: typeof SAMPLE_PROFILE) => void;
    let finishRefresh!: (profiles: Array<typeof SAMPLE_PROFILE>) => void;
    mockApi.updateProfile.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finishPatch = resolve;
        }),
    );
    mockApi.listProfiles.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finishRefresh = resolve;
        }),
    );
    fireEvent.click(timezone);
    expect(mockApi.updateProfile).toHaveBeenCalledWith(SAMPLE_PROFILE.id, { ipBased: ["locale"] });
    expect(timezone).toBeDisabled();
    expect(languages).toBeDisabled();
    expect(geo).toBeDisabled();
    fireEvent.click(languages);
    expect(mockApi.updateProfile).toHaveBeenCalledTimes(1);

    const refreshed = { ...SAMPLE_PROFILE, ipBased: ["locale"] };
    await act(async () => finishPatch(refreshed));
    expect(languages).toBeDisabled();
    await act(async () => finishRefresh([refreshed, RUNNING_PROFILE]));
    await waitFor(() => expect(languages).toBeEnabled());
    expect(timezone).not.toBeChecked();
    mockApi.updateProfile.mockResolvedValueOnce({ ...refreshed, ipBased: ["locale", "languages"] });
    fireEvent.click(languages);
    expect(mockApi.updateProfile).toHaveBeenLastCalledWith(SAMPLE_PROFILE.id, {
      ipBased: ["locale", "languages"],
    });
    await waitFor(() => expect(languages).toBeEnabled());
  });

  it("keeps the guard with its profile when another profile is selected", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByText("Paypal BE"));
    fireEvent.click(screen.getByRole("button", { name: "Proxy & Location" }));
    let finishPatch!: (profile: typeof SAMPLE_PROFILE) => void;
    mockApi.updateProfile.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finishPatch = resolve;
        }),
    );
    fireEvent.click(screen.getByRole("switch", { name: "Timezone based on IP" }));
    fireEvent.click(screen.getByText("Shop US"));
    const languages = screen.getByRole("switch", { name: "Languages based on IP" });
    expect(languages).toBeEnabled();
    fireEvent.click(screen.getByText("Paypal BE"));
    expect(screen.getByRole("switch", { name: "Languages based on IP" })).toBeDisabled();
    await act(async () => finishPatch({ ...SAMPLE_PROFILE, ipBased: ["locale"] }));
    await waitFor(() =>
      expect(screen.getByRole("switch", { name: "Languages based on IP" })).toBeEnabled(),
    );
  });

  it("allows retry after a failed write without optimistic success", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
    fireEvent.click(screen.getByText("Paypal BE"));
    fireEvent.click(screen.getByRole("button", { name: "Proxy & Location" }));
    const timezone = screen.getByRole("switch", { name: "Timezone based on IP" });
    const languages = screen.getByRole("switch", { name: "Languages based on IP" });
    mockApi.updateProfile.mockRejectedValueOnce(new Error("write failed"));
    fireEvent.click(timezone);
    await waitFor(() => expect(languages).toBeEnabled());
    expect(timezone).toBeChecked();
    fireEvent.click(languages);
    expect(mockApi.updateProfile).toHaveBeenLastCalledWith(SAMPLE_PROFILE.id, {
      ipBased: ["timezone", "locale", "languages"],
    });
    await waitFor(() => expect(languages).toBeEnabled());
  });
});
