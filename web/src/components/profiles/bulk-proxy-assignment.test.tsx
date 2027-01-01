import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { SAMPLE_PROXY } from "@/test/fixtures";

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
const lockedPool = {
  ...SAMPLE_PROXY,
  id: "locked-pool",
  pass: null,
  user: "fixture",
  label: "Locked pool",
};
const usablePool = { ...SAMPLE_PROXY, id: "usable-pool", pass: null, label: "Usable pool" };

async function openProxyDialog() {
  render(<NumeraApp />);
  await screen.findByText("Paypal BE");
  fireEvent.click(screen.getByLabelText("Select all profiles"));
  fireEvent.click(screen.getByRole("button", { name: "Search profiles" }));
  fireEvent.change(screen.getByPlaceholderText("Search profiles..."), {
    target: { value: "Paypal" },
  });
  expect(screen.queryByText("Shop US")).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Proxy" }));
  await screen.findByRole("dialog", { name: "Assign proxy to selected profiles" });
}

function applyProxy(id: string) {
  fireEvent.change(screen.getByRole("combobox"), { target: { value: id } });
  fireEvent.click(screen.getByRole("button", { name: /Apply to/ }));
}

describe("bulk proxy pool assignment", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    mockApi.listProxies.mockResolvedValue([lockedPool, usablePool]);
    mockApi.assignProxies.mockResolvedValue({ ok: true });
  });

  afterEach(() => vi.restoreAllMocks());

  it.each([
    [409, "Selected proxy password is unavailable"],
    [400, "Selected proxy no longer exists"],
  ])(
    "keeps a rejected pool assignment open without a generic write (%i)",
    async (status, message) => {
      mockApi.assignProxies.mockRejectedValueOnce(new ApiError(message, status));
      await openProxyDialog();
      const initialReads = mockApi.listProfiles.mock.calls.length;
      applyProxy("locked-pool");
      await waitFor(() =>
        expect(mockApi.assignProxies).toHaveBeenCalledExactlyOnceWith({
          proxyIds: ["locked-pool"],
          profileIds: ["prof-1"],
        }),
      );
      await screen.findByText(message);
      expect(mockApi.bulkUpdateProfiles).not.toHaveBeenCalled();
      expect(mockApi.listProfiles).toHaveBeenCalledTimes(initialReads);
      expect(
        screen.getByRole("dialog", { name: "Assign proxy to selected profiles" }),
      ).toBeInTheDocument();
      expect(screen.getByRole("combobox")).toHaveValue("locked-pool");
    },
  );

  it("assigns the selected pool ID to the visible selection and refreshes on success", async () => {
    await openProxyDialog();
    const initialReads = mockApi.listProfiles.mock.calls.length;
    applyProxy("usable-pool");
    await waitFor(() =>
      expect(mockApi.assignProxies).toHaveBeenCalledExactlyOnceWith({
        proxyIds: ["usable-pool"],
        profileIds: ["prof-1"],
      }),
    );
    await waitFor(() => expect(mockApi.listProfiles).toHaveBeenCalledTimes(initialReads + 1));
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
    expect(mockApi.bulkUpdateProfiles).not.toHaveBeenCalled();
  });

  it("clears the proxy only when No proxy is explicitly selected", async () => {
    await openProxyDialog();
    applyProxy("");
    await waitFor(() =>
      expect(mockApi.bulkUpdateProfiles).toHaveBeenCalledExactlyOnceWith(["prof-1"], {
        proxy: null,
      }),
    );
    expect(mockApi.assignProxies).not.toHaveBeenCalled();
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("sends ID-only options and preserves the empty no-argument assignment body", async () => {
    const { api: realApi } = await vi.importActual<{ api: typeof api }>("@/api/endpoints");
    const fetchSpy = vi
      .spyOn(globalThis, "fetch")
      .mockImplementation(
        async () => new Response(JSON.stringify({ assigned: 1, pool: 1 }), { status: 200 }),
      );
    await realApi.assignProxies({ proxyIds: ["locked-pool"], profileIds: ["prof-1"] });
    await realApi.assignProxies();
    await expect(realApi.assignProxies({ proxyIds: [], profileIds: ["prof-1"] })).rejects.toThrow(
      "Explicit proxy assignment",
    );
    await expect(
      realApi.assignProxies({ proxyIds: ["locked-pool"], profileIds: [] }),
    ).rejects.toThrow("Explicit proxy assignment");
    expect(fetchSpy.mock.calls.map(([path, init]) => [path, init?.method, init?.body])).toEqual([
      ["/api/proxies/assign", "POST", '{"proxyIds":["locked-pool"],"profileIds":["prof-1"]}'],
      ["/api/proxies/assign", "POST", "{}"],
    ]);
  });
});
