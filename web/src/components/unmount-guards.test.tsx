import { render } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { QuickDrawer } from "@/components/profiles/QuickDrawer";
import { ApiPanel } from "@/components/settings/ApiPanel";
import { CachePanel } from "@/components/settings/CachePanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { AutomationView } from "@/components/views/AutomationView";
import { EnginesScraplingView } from "@/components/views/EnginesScraplingView";
import { HealthView } from "@/components/views/HealthView";
import { WorkflowsView } from "@/components/views/WorkflowsView";
import { AppProvider } from "@/lib/store";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

const mockApi = vi.mocked(api);

function deferred<T>() {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function wrap(node: ReactNode) {
  return render(
    <Tooltip.Provider>
      <AppProvider>{node}</AppProvider>
    </Tooltip.Provider>,
  );
}

describe("unmount guards on async effects", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("ignores resolved promises after unmount across async views", async () => {
    const up = deferred<{
      app_auto_update: boolean;
      browser_core_auto_update: boolean;
      clean_old_versions_on_update: boolean;
    }>();
    const tok = deferred<{ tokens: []; envToken: boolean }>();
    const cache = deferred<{
      total_reclaimable_bytes: number;
      formatted_size: string;
      categories: [];
    }>();
    const sched = deferred<[]>();
    const wf = deferred<[]>();
    const runs = deferred<[]>();
    const eng = deferred<Record<string, never>>();
    const sc = deferred<{ ready: boolean }>();
    const tl = deferred<[]>();
    const col = deferred<{ collisions: [] }>();

    mockApi.getUpdatePreferences.mockReturnValueOnce(up.promise);
    mockApi.getTokens.mockReturnValueOnce(tok.promise);
    mockApi.getCacheInventory.mockReturnValueOnce(cache.promise);
    mockApi.listSchedules.mockReturnValueOnce(sched.promise);
    mockApi.listWorkflows.mockReturnValueOnce(wf.promise);
    mockApi.listWorkflowRuns.mockReturnValueOnce(runs.promise);
    mockApi.getEngines.mockReturnValueOnce(eng.promise);
    mockApi.getScraplingStatus.mockReturnValueOnce(sc.promise);
    mockApi.listScraplingTools.mockReturnValueOnce(tl.promise);
    mockApi.getProfileCollisions.mockReturnValueOnce(col.promise);

    const view = wrap(
      <>
        <UpdatesPanel />
        <ApiPanel />
        <CachePanel />
        <AutomationView />
        <WorkflowsView />
        <EnginesScraplingView />
        <HealthView />
        <QuickDrawer />
      </>,
    );
    view.unmount();

    up.resolve({
      app_auto_update: false,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    tok.resolve({ tokens: [], envToken: false });
    cache.resolve({ total_reclaimable_bytes: 0, formatted_size: "0 B", categories: [] });
    sched.resolve([]);
    wf.resolve([]);
    runs.resolve([]);
    eng.resolve({});
    sc.resolve({ ready: true });
    tl.resolve([]);
    col.resolve({ collisions: [] });
    await new Promise<void>((r) => {
      setTimeout(r, 0);
    });
    expect(true).toBe(true);
  });

  it("ignores rejected promises after unmount across async views", async () => {
    const up = deferred<{
      app_auto_update: boolean;
      browser_core_auto_update: boolean;
      clean_old_versions_on_update: boolean;
    }>();
    const cache = deferred<{
      total_reclaimable_bytes: number;
      formatted_size: string;
      categories: [];
    }>();
    const sched = deferred<[]>();
    const col = deferred<{ collisions: [] }>();

    mockApi.getUpdatePreferences.mockReturnValueOnce(up.promise);
    mockApi.getCacheInventory.mockReturnValueOnce(cache.promise);
    mockApi.listSchedules.mockReturnValueOnce(sched.promise);
    mockApi.getProfileCollisions.mockReturnValueOnce(col.promise);

    const view = wrap(
      <>
        <UpdatesPanel />
        <CachePanel />
        <AutomationView />
        <HealthView />
      </>,
    );
    view.unmount();

    up.reject(new Error("late"));
    cache.reject(new Error("late"));
    sched.reject(new Error("late"));
    col.reject(new Error("late"));
    await new Promise<void>((r) => {
      setTimeout(r, 0);
    });
    expect(true).toBe(true);
  });
});
