import { afterEach, describe, expect, it, vi } from "vitest";
import {
  ApiError,
  apiRequest,
  bridgeGet,
  bridgePost,
  getAuthToken,
  isAllowedExternalUrl,
  onBridgeReady,
  setAuthToken,
  validateBridge,
  windowAction,
} from "./client";
import { api } from "./endpoints";

const VALID_TOKEN = "a".repeat(40);

describe("api/client & desktop bridge contract", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    window.localStorage.clear();
    delete window.__NUMERA_UPDATES__;
  });

  it("stores and clears auth token", () => {
    expect(getAuthToken()).toBe("");
    setAuthToken(" tok-123 ");
    expect(getAuthToken()).toBe("tok-123");
    setAuthToken("");
    expect(getAuthToken()).toBe("");
  });

  it("attaches bearer header and parses JSON responses", async () => {
    setAuthToken("secret-tok");
    const fetchSpy = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response(JSON.stringify({ ok: true }), { status: 200 }));
    const out = await apiRequest<{ ok: boolean }>("GET", "/api/health");
    expect(out.ok).toBe(true);
    const headers = (fetchSpy.mock.calls[0]?.[1]?.headers ?? {}) as Record<string, string>;
    expect(headers.Authorization).toBe("Bearer secret-tok");
  });

  it("throws ApiError with detail or 401 message on errors", async () => {
    vi.spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ detail: "boom", code: "BAD" }), { status: 400 }),
      )
      .mockResolvedValueOnce(new Response("", { status: 401 }));

    await expect(apiRequest("GET", "/api/profiles")).rejects.toMatchObject({
      name: "ApiError",
      status: 400,
      message: "boom",
      kind: "BAD",
    });
    await expect(apiRequest("GET", "/api/profiles")).rejects.toBeInstanceOf(ApiError);
  });

  it("validates injected __NUMERA_UPDATES__ bridge strictly", () => {
    expect(validateBridge(null)).toBeNull();
    expect(validateBridge({ endpoint: "https://evil.example:80", token: VALID_TOKEN })).toBeNull();
    expect(
      validateBridge({ endpoint: "http://127.0.0.1:4567/path", token: VALID_TOKEN }),
    ).toBeNull();
    expect(validateBridge({ endpoint: "http://127.0.0.1:4567", token: "short" })).toBeNull();
    expect(
      validateBridge({ endpoint: "http://127.0.0.1:4567", token: `${VALID_TOKEN}!` }),
    ).toBeNull();
    expect(validateBridge({ endpoint: "http://127.0.0.1:4567", token: VALID_TOKEN })).toEqual({
      endpoint: "http://127.0.0.1:4567",
      token: VALID_TOKEN,
    });
  });

  it("listens for numera-updates-ready and posts /window & /status securely", async () => {
    const readySpy = vi.fn();
    const unsub = onBridgeReady(readySpy);
    expect(readySpy).not.toHaveBeenCalled();

    Object.defineProperty(window, "__NUMERA_UPDATES__", {
      value: { endpoint: "http://127.0.0.1:4567", token: VALID_TOKEN },
      configurable: true,
    });
    window.dispatchEvent(new Event("numera-updates-ready"));
    expect(readySpy).toHaveBeenCalledTimes(1);
    unsub();

    const fetchSpy = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ ok: true, action: "toggle-maximize", maximized: false }), {
          status: 200,
        }),
      )
      .mockResolvedValueOnce(new Response(JSON.stringify({ state: "idle" }), { status: 200 }));

    const winRes = await windowAction("toggle-maximize");
    expect(winRes?.maximized).toBe(false);
    expect(fetchSpy.mock.calls[0]?.[0]).toBe("http://127.0.0.1:4567/window");
    expect(fetchSpy.mock.calls[0]?.[1]?.credentials).toBe("omit");
    expect(fetchSpy.mock.calls[0]?.[1]?.redirect).toBe("error");

    const statusRes = await bridgeGet<{ state: string }>("/status");
    expect(statusRes?.state).toBe("idle");
    expect(await bridgePost("/theme", { theme: "dark" })).toBeNull();
  });

  it("allows only Numera Browser GitHub URLs externally", () => {
    expect(isAllowedExternalUrl("https://github.com/KiaroSama/Numera-Browser")).toBe(true);
    expect(isAllowedExternalUrl("https://github.com/KiaroSama/Numera-Browser/releases")).toBe(true);
    expect(isAllowedExternalUrl("https://github.com/KiaroSama/Numera-Browser-evil")).toBe(false);
    expect(isAllowedExternalUrl("https://evil.example")).toBe(false);
  });

  it("calls real engine endpoints with expected methods", async () => {
    const fetchSpy = vi
      .spyOn(globalThis, "fetch")
      .mockImplementation(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));
    await api.listProfiles();
    await api.deleteProfile("abc", false);
    await api.restoreTrash("abc");
    await api.addProxiesText("127.0.0.1:8080");
    await api.runScraplingTool("fetch", { url: "https://example.org" });
    await api.getCacheInventory();
    await api.cleanCache();

    expect(fetchSpy.mock.calls.map((c) => [c[1]?.method, c[0]])).toEqual([
      ["GET", "/api/profiles"],
      ["DELETE", "/api/profiles/abc?permanent=false"],
      ["POST", "/api/profiles/abc/restore"],
      ["POST", "/api/proxies"],
      ["POST", "/api/scrapling/tools/fetch"],
      ["GET", "/api/storage/caches"],
      ["POST", "/api/storage/caches/clean"],
    ]);
  });
});
