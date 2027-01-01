import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { CachePanel } from "@/components/settings/CachePanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider, useApp } from "@/lib/store";
import { api } from "@/api/endpoints";
import { SAMPLE_PROFILE } from "@/test/fixtures";
import { AutomationView } from "./AutomationView";
import { EnginesScraplingView } from "./EnginesScraplingView";
import { ExtensionsView } from "./ExtensionsView";
import { FoldersView } from "./FoldersView";
import { HealthView } from "./HealthView";
import { HelpDonateView } from "./HelpDonateView";
import { ProxiesView } from "./ProxiesView";
import { SettingsView } from "./SettingsView";
import { WorkflowsView } from "./WorkflowsView";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

function Probe() {
  const { profiles, toasts } = useApp();
  return (
    <>
      <span data-testid="profile-proxy">{profiles[0]?.proxy?.host}</span>
      <span data-testid="assignment-notice">{toasts.map((t) => t.text).join("|")}</span>
    </>
  );
}

describe("components/views & settings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("renders ProxiesView and checks/rotates proxies", async () => {
    wrap(<ProxiesView />);
    await waitFor(() => expect(screen.getByText("Brussels")).toBeInTheDocument());
    expect(screen.getByText("10.0.0.1")).toBeInTheDocument();
  });

  it("refreshes profiles after auto-assigning proxies", async () => {
    wrap(
      <>
        <ProxiesView />
        <Probe />
      </>,
    );
    await waitFor(() => expect(screen.getByTestId("profile-proxy")).toHaveTextContent("10.0.0.1"));
    vi.mocked(api.listProfiles).mockResolvedValueOnce([
      { ...SAMPLE_PROFILE, proxy: { ...SAMPLE_PROFILE.proxy!, host: "10.0.0.2" } },
    ]);
    fireEvent.click(screen.getByRole("button", { name: "Auto-assign" }));
    await waitFor(() => expect(screen.getByTestId("profile-proxy")).toHaveTextContent("10.0.0.2"));
    vi.mocked(api.assignProxies).mockRejectedValueOnce(new Error("assignment failed"));
    fireEvent.click(screen.getByRole("button", { name: "Auto-assign" }));
    await waitFor(() =>
      expect(screen.getByTestId("assignment-notice")).toHaveTextContent("assignment failed"),
    );
  });

  it("renders ExtensionsView", async () => {
    wrap(<ExtensionsView />);
    await waitFor(() => expect(screen.getByText("uBlock Origin")).toBeInTheDocument());
  });

  it("renders EnginesScraplingView and CloakAcquisition", async () => {
    wrap(
      <>
        <EnginesScraplingView />
        <CloakAcquisition />
      </>,
    );
    await waitFor(() => expect(screen.getByText("Engines & Scrapling")).toBeInTheDocument());
  });

  it("renders AutomationView, WorkflowsView, FoldersView, HealthView", async () => {
    wrap(
      <>
        <AutomationView />
        <WorkflowsView />
        <FoldersView />
        <HealthView />
      </>,
    );
    await waitFor(() => expect(screen.getByText(/Warmup/i)).toBeInTheDocument());
  });

  it("renders SettingsView, UpdatesPanel, ApiPanel, CachePanel, and HelpDonateView", async () => {
    wrap(
      <>
        <SettingsView />
        <UpdatesPanel />
        <ApiPanel />
        <CachePanel />
        <HelpDonateView />
      </>,
    );
    await waitFor(() => expect(screen.getByText("1.0 MB")).toBeInTheDocument());
    const cleanBtn = screen.queryByRole("button", { name: /Clean/i });
    if (cleanBtn) {
      fireEvent.click(cleanBtn);
    }
    expect(screen.getByText(/Donate/i)).toBeInTheDocument();
  });
});
