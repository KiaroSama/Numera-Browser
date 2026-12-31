import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { EditorAdvancedTab } from "@/components/editor/EditorAdvancedTab";
import {
  EditorBookmarksTab,
  EditorCookiesTab,
  EditorExtensionsTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "@/components/editor/EditorTabs";
import { ProfileSummary } from "@/components/editor/ProfileSummary";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Tooltip } from "@/components/ui/primitives";
import { ProxiesView } from "@/components/views/ProxiesView";
import type { ProfileRecord } from "@/core/types";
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

describe("final branch pass toward >= 85%", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    delete window.__NUMERA_UPDATES__;
    Object.defineProperty(window, "isSecureContext", { configurable: true, value: false });
    Object.defineProperty(document, "execCommand", {
      configurable: true,
      value: vi.fn(() => false),
    });
    URL.createObjectURL = vi.fn(() => "blob:mock");
    URL.revokeObjectURL = vi.fn();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("covers ProfileSummary empty, full, ipBased, and risk/good grades", () => {
    const emptyDraft: ProfileRecord = {
      id: "s-1",
      name: "",
      folder: "",
      status: "idle",
      os: "",
      tags: [],
      engine: null,
      browser: "",
      browserVersion: "",
      userAgent: "",
      screen: "",
      cores: 0,
      memory: 0,
      webglVendor: "",
      webglRenderer: "",
      canvas: "",
      webrtc: "",
      audio: "",
      fonts: "",
      locale: "",
      timezone: "",
      geo: "",
      clientRects: "",
      webglImage: "",
      mediaVideo: 1,
      mediaAudio: 1,
      dnt: false,
      proxy: null,
      notes: "",
      startupUrls: "",
      extensions: "",
      bookmarks: "",
      lastActive: "never",
    };
    const { rerender } = render(<ProfileSummary draft={emptyDraft} />);
    expect(screen.getByText("149")).toBeInTheDocument();
    expect(screen.getByText("none")).toBeInTheDocument();
    expect(screen.getByText("1920x1080")).toBeInTheDocument();
    expect(screen.getByText("(1|1|1)")).toBeInTheDocument();
    expect(screen.getByText("false")).toBeInTheDocument();

    const fullRiskDraft: ProfileRecord = {
      ...emptyDraft,
      name: "Risky Profile",
      os: "Windows",
      webglRenderer: "Apple M3 Max",
      proxy: { type: "", host: "10.0.0.1", port: "8080" },
      ipBased: ["languages", "timezone"],
      fontList: "Arial, Georgia",
      mediaVideo: 2,
      mediaAudio: 3,
      mediaSpeakers: 4,
      dnt: true,
      userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0.0.0",
    };
    rerender(<ProfileSummary draft={fullRiskDraft} />);
    expect(screen.getByText("http://10.0.0.1")).toBeInTheDocument();
    expect(screen.getAllByText("based on ip").length).toBe(2);
    expect(screen.getByText("2")).toBeInTheDocument();
    expect(screen.getByText("(2|3|4)")).toBeInTheDocument();
    expect(screen.getByText("true")).toBeInTheDocument();
    expect(screen.getByText("55%")).toBeInTheDocument();
  });

  it("covers EditorTabs fallbacks across Overview, Proxy, Timezone, Geolocation, Cookies, Extensions, Bookmarks", async () => {
    const update = vi.fn();
    mockApi.getCatalog.mockRejectedValueOnce(new Error("no catalogs"));
    mockApi.testProfileProxy
      .mockResolvedValueOnce({ ok: false })
      .mockRejectedValueOnce(new Error("proxy boom"));
    mockApi.importProfileCookies
      .mockResolvedValueOnce({ ok: true })
      .mockRejectedValueOnce(new Error("bad import"));

    const minimalDraft: ProfileRecord = {
      ...SAMPLE_PROFILE,
      id: "ed-1",
      _new: true,
      osPreset: "",
      proxy: null,
      startupUrls: "",
      tags: [],
      notes: "",
      extensions: "",
      bookmarks: "",
      geo: "",
      geoLat: undefined,
      geoLon: undefined,
      geoAccuracy: undefined,
      ipBased: ["timezone", "languages", "geolocation"],
    };

    wrap(
      <div>
        <EditorOverviewTab draft={minimalDraft} update={update} />
        <EditorProxyTab draft={minimalDraft} update={update} />
        <EditorTimezoneTab draft={minimalDraft} update={update} />
        <EditorGeolocationTab draft={minimalDraft} update={update} />
        <EditorCookiesTab draft={minimalDraft} />
        <EditorExtensionsTab draft={minimalDraft} update={update} />
        <EditorBookmarksTab draft={minimalDraft} update={update} />
      </div>,
    );

    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Windows 10" })).toBeInTheDocument(),
    );

    // Overview preset button, startup, tags, notes
    fireEvent.click(screen.getByRole("button", { name: "Windows 10" }));
    fireEvent.change(screen.getByLabelText(/Startup URLs/i), {
      target: { value: "https://a.example" },
    });
    fireEvent.change(screen.getByLabelText(/Tags/i), { target: { value: "alpha, beta" } });
    fireEvent.change(screen.getByLabelText(/Notes/i), { target: { value: "memo" } });
    expect(update).toHaveBeenCalled();

    // Proxy: none -> yours -> check on _new
    expect(screen.getByText(/directly without a proxy/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("radio", { name: "Your proxy" }));
    expect(update).toHaveBeenCalledWith({
      proxy: { type: "http", host: "127.0.0.1", port: "8080" },
    });

    // Geolocation auto toggle on
    fireEvent.click(screen.getByRole("switch", { name: "Fill geolocation based on external IP" }));
    // Timezone & Language auto toggles
    fireEvent.click(screen.getByRole("switch", { name: "Fill timezone based on external IP" }));
    fireEvent.click(screen.getByRole("switch", { name: "Fill language based on external IP" }));

    // Cookies _new guard
    const cookieBox = screen.getByPlaceholderText(/Paste JSON cookie/i);
    fireEvent.change(cookieBox, { target: { value: "[]" } });
    fireEvent.click(screen.getByRole("button", { name: "Import Cookies" }));

    // Extensions & Bookmarks
    fireEvent.change(screen.getByLabelText(/Extension folder paths/i), {
      target: { value: String.raw`C:\ext` },
    });
    fireEvent.change(screen.getByLabelText(/Edit Bookmarks/i), {
      target: { value: "Work::Home::https://example.org" },
    });

    // Re-render saved profile with manual tz/lang/geo and bare proxy fields
    const savedDraft: ProfileRecord = {
      ...minimalDraft,
      _new: false,
      proxy: { type: "", host: "127.0.0.1", port: "" },
      ipBased: [],
      geo: "Allow",
    };
    wrap(
      <div>
        <EditorProxyTab draft={savedDraft} update={update} />
        <EditorTimezoneTab draft={savedDraft} update={update} />
        <EditorGeolocationTab draft={savedDraft} update={update} />
        <EditorCookiesTab draft={savedDraft} />
      </div>,
    );

    const checkBtn = screen.getByRole("button", { name: "Check Proxy" });
    fireEvent.click(checkBtn);
    await waitFor(() => expect(mockApi.testProfileProxy).toHaveBeenCalledTimes(1));
    fireEvent.click(checkBtn);
    await waitFor(() => expect(mockApi.testProfileProxy).toHaveBeenCalledTimes(2));

    // Proxy host/port/user/pass/rotateUrl and switch back to none
    fireEvent.change(screen.getByPlaceholderText("IP Address or Host"), {
      target: { value: "10.1.1.1" },
    });
    fireEvent.change(screen.getByPlaceholderText("Port"), { target: { value: "9090" } });
    fireEvent.change(screen.getByPlaceholderText("Proxy Username"), { target: { value: "u" } });
    fireEvent.change(screen.getByPlaceholderText("Proxy Password"), { target: { value: "p" } });
    fireEvent.change(screen.getByPlaceholderText(/Change IP URL/i), {
      target: { value: "https://rotate.example" },
    });

    // Geolocation manual fields incl. empty accuracy -> || 100
    fireEvent.change(screen.getByPlaceholderText("40.7128"), { target: { value: "51.5" } });
    fireEvent.change(screen.getByPlaceholderText("-74.0060"), { target: { value: "-0.1" } });
    fireEvent.change(screen.getByDisplayValue("100"), { target: { value: "" } });

    // Cookies: invalid JSON then valid then failing API
    const savedCookieBox = screen.getAllByPlaceholderText(/Paste JSON cookie/i)[1];
    const importBtn = screen.getAllByRole("button", { name: "Import Cookies" })[1];
    fireEvent.change(savedCookieBox, { target: { value: "{bad" } });
    fireEvent.click(importBtn);
    fireEvent.change(savedCookieBox, { target: { value: '[{"name":"a"}]' } });
    fireEvent.click(importBtn);
    await waitFor(() => expect(mockApi.importProfileCookies).toHaveBeenCalledTimes(1));
    fireEvent.change(savedCookieBox, { target: { value: '[{"name":"b"}]' } });
    fireEvent.click(importBtn);
    await waitFor(() => expect(mockApi.importProfileCookies).toHaveBeenCalledTimes(2));
  });

  it("covers EditorAdvancedTab Android, Real fonts, >8 fonts modal, clipboard ok/fail, segments", async () => {
    const update = vi.fn();
    Object.defineProperty(window, "isSecureContext", { configurable: true, value: true });
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: {
        writeText: vi
          .fn()
          .mockResolvedValueOnce(undefined)
          .mockRejectedValueOnce(new Error("denied")),
      },
    });

    const androidDraft: ProfileRecord = {
      ...SAMPLE_PROFILE,
      os: "Android",
      fonts: "Masked",
      fontList: "F1, F2, F3, F4, F5, F6, F7, F8, F9, F10",
      ipBased: ["languages"],
      locale: "",
      canvas: "",
      clientRects: "",
      audio: "",
      webglImage: "",
      mediaVideo: 0,
      mediaAudio: 0,
      mediaSpeakers: undefined,
    };

    wrap(<EditorAdvancedTab draft={androidDraft} update={update} />);

    // Copy UA success and failure
    const copyBtn = screen.getByRole("button", { name: "Copy User-Agent" });
    fireEvent.click(copyBtn);
    await waitFor(() => expect(navigator.clipboard.writeText).toHaveBeenCalledTimes(1));
    fireEvent.click(copyBtn);
    await waitFor(() => expect(navigator.clipboard.writeText).toHaveBeenCalledTimes(2));

    // Toggle language auto off
    fireEvent.click(screen.getByRole("switch", { name: "Languages based on IP" }));
    // "...and 2 more" fonts button
    fireEvent.click(screen.getByRole("button", { name: /\.\.\.and 2 more/i }));
    const saveFonts = await screen.findByRole("button", { name: "Save" });
    fireEvent.click(saveFonts);

    // Media inputs empty -> || 0
    for (const num of screen.getAllByRole("spinbutton")) {
      fireEvent.change(num, { target: { value: "" } });
    }

    // Hardware segments
    for (const label of ["Off", "Block", "Noise"]) {
      const radios = screen.getAllByRole("radio", { name: label });
      for (const radio of radios) {
        fireEvent.click(radio);
      }
    }

    // Toggle fonts Real
    fireEvent.click(screen.getByRole("switch", { name: "Enable fonts list masking" }));
    expect(update).toHaveBeenCalledWith({ fonts: "Real" });

    // WebGL vendor & renderer change
    const combos = screen.getAllByRole("combobox");
    const vendorSel = combos.at(-2);
    const rendererSel = combos.at(-1);
    if (vendorSel) {
      fireEvent.change(vendorSel, { target: { value: "Apple Inc." } });
    }
    if (rendererSel) {
      fireEvent.change(rendererSel, { target: { value: "" } });
    }
  });

  it("covers ProxiesView tabs, selection, empty guards, and error paths", async () => {
    mockApi.listProxies.mockResolvedValue([
      { id: "p-ok", label: "OK", type: "http", host: "1.1.1.1", port: "8080", status: "ok" },
      {
        id: "p-err",
        label: "BAD",
        type: "socks5",
        host: "2.2.2.2",
        port: "1080",
        status: "failed",
      },
      {
        id: "p-arc",
        label: "OLD",
        type: "http",
        host: "3.3.3.3",
        port: "8080",
        archived: true,
        status: "ok",
      },
    ]);
    mockApi.addProxiesText.mockRejectedValueOnce(new Error("add fail"));
    mockApi.testProxy.mockRejectedValueOnce(new Error("one fail"));
    mockApi.testProxies.mockRejectedValueOnce(new Error("bulk test fail"));
    mockApi.archiveProxies.mockRejectedValueOnce(new Error("archive fail"));
    mockApi.exportProxies.mockRejectedValueOnce(new Error("export fail"));

    wrap(<ProxiesView />);
    await waitFor(() => expect(screen.getByText("OK")).toBeInTheDocument());

    // Select all then deselect
    const selectAll = screen.getByLabelText("Select all proxies");
    fireEvent.click(selectAll);
    fireEvent.click(selectAll);

    // Bulk test fallback to all visible (reject)
    fireEvent.click(screen.getByRole("button", { name: /Test all/i }));
    await waitFor(() => expect(mockApi.testProxies).toHaveBeenCalledTimes(1));

    // Export fallback (reject)
    fireEvent.click(screen.getByRole("button", { name: "Export" }));
    await waitFor(() => expect(mockApi.exportProxies).toHaveBeenCalledTimes(1));

    // Add proxy error path
    fireEvent.click(screen.getByRole("button", { name: "Add Proxy" }));
    const tb = await screen.findByRole("textbox");
    fireEvent.change(tb, { target: { value: "1.2.3.4:8080" } });
    fireEvent.click(screen.getByRole("button", { name: "Add proxies" }));
    await waitFor(() => expect(mockApi.addProxiesText).toHaveBeenCalledTimes(1));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());

    // Errors tab
    fireEvent.click(screen.getByRole("button", { name: "Errors" }));
    expect(screen.getByText("BAD")).toBeInTheDocument();
    expect(screen.queryByText("OK")).not.toBeInTheDocument();

    // Archive tab -> select row -> Restore (reject)
    fireEvent.click(screen.getByRole("button", { name: "Archive" }));
    expect(screen.getByText("OLD")).toBeInTheDocument();
    fireEvent.click(screen.getByLabelText("Select all proxies"));
    fireEvent.click(screen.getByRole("button", { name: "Restore" }));
    await waitFor(() => expect(mockApi.archiveProxies).toHaveBeenCalledWith(["p-arc"], false));

    // Delete confirm dialog (just invoke askConfirm branch)
    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    expect(mockApi.archiveProxies).toHaveBeenCalledTimes(1);
  });

  it("covers UpdatesPanel bridge approval (download/install/null), no-version offer, apply errors", async () => {
    let statusStep = 0;
    const fetchMock = vi.spyOn(globalThis, "fetch").mockImplementation(async (input) => {
      const url = typeof input === "string" ? input : "href" in input ? input.href : input.url;
      if (url.endsWith("/status")) {
        statusStep += 1;
        if (statusStep === 1) {
          return new Response(JSON.stringify({ state: "idle", offer: { id: "off-1" } }), {
            status: 200,
          });
        }
        return new Response(
          JSON.stringify({ state: "ready", offer: { id: "off-2", version: "0.10.0" } }),
          { status: 200 },
        );
      }
      if (url.endsWith("/download") || url.endsWith("/cancel")) {
        return new Response("nope", { status: 500 });
      }
      if (url.endsWith("/install")) {
        return new Response(JSON.stringify({ state: "installing", offer: null }), {
          status: 200,
        });
      }
      return new Response(JSON.stringify({ state: "idle", offer: null }), { status: 200 });
    });

    window.__NUMERA_UPDATES__ = {
      endpoint: "http://127.0.0.1:49999",
      token: "a".repeat(40),
    };

    mockApi.getUpdatePreferences.mockResolvedValueOnce({
      app_auto_update: false,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    mockApi.saveUpdatePreferences.mockRejectedValueOnce(new Error("save pref fail"));
    mockApi.checkUpdates.mockRejectedValueOnce(new Error("check fail")).mockResolvedValueOnce({
      channel: "app",
      state: "available",
      offerId: "off-9",
      app: { update_available: true, latest_version: "0.10.0" },
    });
    mockApi.applyUpdates.mockRejectedValueOnce(new Error("apply fail"));

    wrap(<UpdatesPanel />);
    await waitFor(() => expect(screen.getByText("Desktop updater")).toBeInTheDocument());

    // Toggle pref (reject)
    fireEvent.click(screen.getByRole("switch", { name: "Automatically check for app updates" }));
    await waitFor(() => expect(mockApi.saveUpdatePreferences).toHaveBeenCalled());

    // Approve download returning null
    fireEvent.click(screen.getByRole("button", { name: "Review update" }));
    fireEvent.click(await screen.findByRole("button", { name: "Approve" }));
    await waitFor(() =>
      expect(fetchMock).toHaveBeenCalledWith(
        expect.stringContaining("/download"),
        expect.anything(),
      ),
    );

    // Cancel triggers re-poll returning ready + version
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.getByText("Available: v0.10.0")).toBeInTheDocument());

    // Approve install returning status
    fireEvent.click(screen.getByRole("button", { name: "Review update" }));
    fireEvent.click(await screen.findByRole("button", { name: "Approve" }));
    await waitFor(() =>
      expect(fetchMock).toHaveBeenCalledWith(
        expect.stringContaining("/install"),
        expect.anything(),
      ),
    );

    // Check channel error then success with offerId
    fireEvent.click(screen.getByRole("button", { name: "Check all updates" }));
    await waitFor(() => expect(mockApi.checkUpdates).toHaveBeenCalledTimes(1));
    fireEvent.click(screen.getByRole("button", { name: "Check app only" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Apply update" })).toBeInTheDocument(),
    );

    // Apply update (reject)
    fireEvent.click(screen.getByRole("button", { name: "Apply update" }));
    const confirmApply = await screen.findAllByRole("button", { name: "Apply update" });
    const lastApply = confirmApply.at(-1);
    if (lastApply) {
      fireEvent.click(lastApply);
    }
    await waitFor(() => expect(mockApi.applyUpdates).toHaveBeenCalledTimes(1));
  });
});
