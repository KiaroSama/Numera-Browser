import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { SAMPLE_PROFILE } from "@/test/fixtures";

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
const withStatus = (status: string) => ({ ...SAMPLE_PROFILE, status });

describe("single profile session lifecycle", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("cancels startup and keeps a pending stop disabled on row, drawer, and menu", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("starting")]);
    mockApi.stopProfile.mockResolvedValueOnce({
      ...withStatus("stopping"),
      cancellation_pending: true,
    });
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("stopping")]);
    render(<NumeraApp />);
    await screen.findByText(SAMPLE_PROFILE.name);
    fireEvent.click(screen.getByLabelText(`Quick settings for ${SAMPLE_PROFILE.name}`));
    const drawer = screen.getByRole("complementary", { name: /Quick settings/ });
    expect(screen.getAllByRole("button", { name: "Cancel start" })).toHaveLength(2);
    fireEvent.click(within(drawer).getByRole("button", { name: "Cancel start" }));
    await screen.findByText(/Stop requested.*Refresh list/);
    expect(mockApi.stopProfile).toHaveBeenCalledExactlyOnceWith(SAMPLE_PROFILE.id);
    expect(mockApi.launchProfile).not.toHaveBeenCalled();
    expect(screen.getAllByRole("button", { name: "Stopping" })).toHaveLength(2);
    for (const button of screen.getAllByRole("button", { name: "Stopping" })) {
      expect(button).toBeDisabled();
    }
    expect(screen.queryByText("Profile stopped.")).not.toBeInTheDocument();
    fireEvent.keyDown(
      screen.getByRole("button", { name: `More actions for ${SAMPLE_PROFILE.name}` }),
      { key: "ArrowDown" },
    );
    expect(await screen.findByRole("menuitem", { name: "Stopping" })).toHaveAttribute(
      "aria-disabled",
      "true",
    );
  });

  it("does not treat an accepted HTTP 202 cancellation as stopped", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("running")]);
    mockApi.stopProfile.mockResolvedValueOnce({
      ...withStatus("stopping"),
      cancellation_pending: true,
    });
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("stopping")]);
    render(<NumeraApp />);
    fireEvent.click(await screen.findByRole("button", { name: "Stop" }));
    await screen.findByText(/Stop requested.*Refresh list/);
    expect(screen.queryByText("Profile stopped.")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Stopping" })).toBeDisabled();
    expect(mockApi.stopProfile).toHaveBeenCalledTimes(1);
  });

  it("routes a menu cancellation to stop, never another launch", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("starting")]);
    mockApi.stopProfile.mockResolvedValueOnce({
      ...withStatus("stopping"),
      cancellation_pending: true,
    });
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("stopping")]);
    render(<NumeraApp />);
    const trigger = await screen.findByRole("button", {
      name: `More actions for ${SAMPLE_PROFILE.name}`,
    });
    fireEvent.keyDown(trigger, { key: "ArrowDown" });
    fireEvent.click(await screen.findByRole("menuitem", { name: "Cancel start" }));
    await screen.findByText(/Stop requested.*Refresh list/);
    expect(mockApi.stopProfile).toHaveBeenCalledExactlyOnceWith(SAMPLE_PROFILE.id);
    expect(mockApi.launchProfile).not.toHaveBeenCalled();
  });

  it("keeps a cancellation accepted if the separate refresh fails", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("running")]);
    mockApi.stopProfile.mockResolvedValueOnce({
      ...withStatus("stopping"),
      cancellation_pending: true,
    });
    mockApi.listProfiles.mockRejectedValueOnce(new Error("offline"));
    render(<NumeraApp />);
    fireEvent.click(await screen.findByRole("button", { name: "Stop" }));
    await screen.findByText(/Stop requested.*refresh failed/i);
    expect(screen.queryByText("Profile stopped.")).not.toBeInTheDocument();
    expect(screen.queryByText(/Could not stop profile/)).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Stopping" })).toBeDisabled();
    expect(mockApi.stopProfile).toHaveBeenCalledTimes(1);
  });

  it("shows a completed stop only after the refreshed row is stopped", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("running")]);
    mockApi.stopProfile.mockResolvedValueOnce(withStatus("stopped"));
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("stopped")]);
    render(<NumeraApp />);
    fireEvent.click(await screen.findByRole("button", { name: "Stop" }));
    await screen.findByText("Profile stopped.");
    await waitFor(() => expect(screen.getByRole("button", { name: "Run" })).toBeEnabled());
    expect(mockApi.launchProfile).not.toHaveBeenCalled();
  });

  it("reports unconfirmed results without asserting that a running profile stopped", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("running")]);
    mockApi.stopProfile.mockResolvedValueOnce(withStatus("running"));
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("running")]);
    render(<NumeraApp />);
    fireEvent.click(await screen.findByRole("button", { name: "Stop" }));
    await screen.findByText(/stopped status is not confirmed/);
    expect(screen.queryByText("Profile stopped.")).not.toBeInTheDocument();
    expect(mockApi.stopProfile).toHaveBeenCalledTimes(1);
  });

  it("does not launch a busy profile", async () => {
    mockApi.listProfiles.mockResolvedValueOnce([withStatus("busy")]);
    render(<NumeraApp />);
    await screen.findByText(SAMPLE_PROFILE.name);
    fireEvent.click(screen.getByLabelText(`Quick settings for ${SAMPLE_PROFILE.name}`));
    for (const button of screen.getAllByRole("button", { name: "Busy" })) {
      expect(button).toBeDisabled();
      fireEvent.click(button);
    }
    expect(mockApi.launchProfile).not.toHaveBeenCalled();
    expect(mockApi.stopProfile).not.toHaveBeenCalled();
  });
});
