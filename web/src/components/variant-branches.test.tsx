import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { ProfileSummary } from "@/components/editor/ProfileSummary";
import { CloakAcquisition } from "@/components/engines/CloakAcquisition";
import { ProfilesView } from "@/components/profiles/ProfilesView";
import { QuickDrawer } from "@/components/profiles/QuickDrawer";
import { TrashTab } from "@/components/profiles/TrashTab";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { EnginesScraplingView } from "@/components/views/EnginesScraplingView";
import { ProxiesView } from "@/components/views/ProxiesView";
import { AppProvider } from "@/lib/store";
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

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

describe("alternate shape and nullish branch variants", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    delete window.__NUMERA_UPDATES__;
  });

  it("covers empty/minimal profiles, risk audit, no-proxy ProfileSummary, and search no-match", async () => {
    const bareProfile = {
      ...SAMPLE_PROFILE,
      id: "bare-1",
      name: "Bare",
      folder: "",
      status: "running",
      tags: [],
      proxy: null,
      notes: "",
      canvas: "",
      audio: "",
      geo: "",
      timezone: "",
      locale: "",
      webglRenderer: "Apple M3",
      os: "Windows",
      osPreset: undefined,
      ipBased: [],
      extensions: "",
      pinned: true,
    };
    mockApi.listProfiles.mockResolvedValue([bareProfile]);
    mockApi.listTrash.mockResolvedValue([]);
    mockApi.listProxies.mockResolvedValue([
      {
        type: "http",
        host: "proxy.local",
        port: 3128,
        status: "failed",
        lastCheck: null,
      },
    ]);

    wrap(
      <>
        <ProfileSummary draft={bareProfile} />
        <ProfilesView />
        <QuickDrawer />
        <ProxiesView />
      </>,
    );
    await waitFor(() => expect(screen.getAllByText("Bare").length).toBeGreaterThanOrEqual(2));
    fireEvent.click(screen.getAllByText("Bare")[1]);
    await waitFor(() =>
      expect(screen.getByRole("complementary", { name: /Quick settings/i })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Search profiles" }));
    fireEvent.change(screen.getByPlaceholderText(/Search/i), {
      target: { value: "no-such-profile" },
    });
    expect(screen.getByText(/No profiles/i)).toBeInTheDocument();
  });

  it("covers engines missing/non-string version, Scrapling bare tools array, and Cloak installed", async () => {
    mockApi.getEngines.mockResolvedValue({
      cloak: { installed: false },
    });
    mockApi.getScraplingStatus.mockResolvedValue({
      ready: false,
      installed: false,
      health: "degraded",
    });
    mockApi.listScraplingTools.mockResolvedValue([
      { name: "fetch", group: "http", description: "HTTP fetch", defaultArgs: '{"url":""}' },
    ]);
    mockApi.getCloakAcquisition.mockResolvedValue({
      available: false,
      installed: true,
      version: "2.0.0",
      reason: "Already installed",
    });
    mockApi.getTokens.mockResolvedValue({
      tokens: [{ id: "t1", name: "NoUse", created: 1_700_000_000, lastUsed: null }],
      envToken: false,
    });

    wrap(
      <>
        <EnginesScraplingView />
        <CloakAcquisition />
        <ApiPanel />
      </>,
    );
    await waitFor(() => expect(screen.getByText("Missing")).toBeInTheDocument());
    expect(screen.getByText("NoUse")).toBeInTheDocument();
    const revBtns = screen.getAllByRole("button", { name: "Review offer" });
    fireEvent.click(revBtns[0]);
    await waitFor(() => expect(screen.getByText("Installed")).toBeInTheDocument());
  });

  it("covers UpdatesPanel downloading/checking status, report without app, and TrashTab empty", async () => {
    Object.defineProperty(window, "__NUMERA_UPDATES__", {
      configurable: true,
      value: { endpoint: "http://127.0.0.1:4567", token: "a".repeat(40) },
    });
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(JSON.stringify({ state: "downloading", offer: null }), { status: 200 }),
    );
    mockApi.checkUpdates.mockResolvedValue({ channel: "browsers", state: "current" });
    mockApi.listTrash.mockResolvedValue([]);

    wrap(
      <>
        <UpdatesPanel />
        <TrashTab />
      </>,
    );
    await waitFor(() => expect(screen.getByText("downloading")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Check all updates" }));
    await waitFor(() => expect(screen.getByText("current")).toBeInTheDocument());
  });
});
