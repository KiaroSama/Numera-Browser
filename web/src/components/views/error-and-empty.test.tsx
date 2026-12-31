import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { CachePanel } from "@/components/settings/CachePanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { ExtensionsView } from "./ExtensionsView";
import { FoldersView } from "./FoldersView";
import { ProxiesView } from "./ProxiesView";
import { WorkflowsView } from "./WorkflowsView";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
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

describe("views empty states and error branches", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    delete window.__NUMERA_UPDATES__;
  });

  it("renders empty states for Proxies, Folders, Extensions, Workflows, ApiPanel", async () => {
    mockApi.listProxies.mockResolvedValue([]);
    mockApi.getConfig.mockResolvedValue({ folders: [], default_extensions: [] });
    mockApi.listExtensions.mockResolvedValue([]);
    mockApi.listWorkflows.mockResolvedValue([]);
    mockApi.listWorkflowRuns.mockResolvedValue([]);
    mockApi.getTokens.mockResolvedValue({ tokens: [], envToken: true });

    wrap(
      <>
        <ProxiesView />
        <FoldersView />
        <ExtensionsView />
        <WorkflowsView />
        <ApiPanel />
      </>,
    );
    await waitFor(() => expect(screen.getByText(/No proxies in this view/i)).toBeInTheDocument());
    await waitFor(() => expect(screen.getByText(/No folders created yet/i)).toBeInTheDocument());
    expect(screen.getByText(/No default extensions configured/i)).toBeInTheDocument();
    expect(screen.getByText(/No workflows saved yet/i)).toBeInTheDocument();
    expect(screen.getByText(/No tokens created yet/i)).toBeInTheDocument();
    expect(screen.getByText("Environment token active")).toBeInTheDocument();
  });

  it("hits error branches in ApiPanel, CachePanel, UpdatesPanel, and CloakAcquisition", async () => {
    mockApi.createToken.mockRejectedValueOnce(new Error("tok fail"));
    mockApi.getCacheInventory.mockRejectedValueOnce(new Error("cache fail"));
    mockApi.getUpdatePreferences.mockRejectedValueOnce(new Error("pref fail"));
    mockApi.checkUpdates.mockRejectedValueOnce(new Error("chk fail"));
    mockApi.getCloakAcquisition.mockRejectedValueOnce(new Error("cloak fail"));

    wrap(
      <>
        <ApiPanel />
        <CachePanel />
        <UpdatesPanel />
        <CloakAcquisition />
      </>,
    );
    await waitFor(() =>
      expect(screen.getByText(/Update preferences aren't available/i)).toBeInTheDocument(),
    );

    fireEvent.change(screen.getByPlaceholderText(/Token name/i), { target: { value: "bad" } });
    fireEvent.click(screen.getByRole("button", { name: "New token" }));
    fireEvent.click(screen.getByRole("button", { name: "Check all updates" }));
    fireEvent.click(screen.getByRole("button", { name: "Review offer" }));
    await waitFor(() => expect(mockApi.getCloakAcquisition).toHaveBeenCalled());

    mockApi.cleanCache.mockRejectedValueOnce(new Error("clean fail"));
    fireEvent.click(screen.getByRole("button", { name: "Clear storage" }));
    await waitFor(() => expect(mockApi.cleanCache).toHaveBeenCalled());
  });
});
