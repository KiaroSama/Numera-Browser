import { act, fireEvent, render, renderHook, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { SAMPLE_PROFILE } from "@/test/fixtures";
import { AppProvider, useApp } from "./store";
import { resolveTheme, useTheme } from "./theme";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
const mockApi = vi.mocked(api);
vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

describe("lib/theme", () => {
  beforeEach(() => {
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.themeSweep;
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("resolves light, dark, and system preferences", () => {
    expect(resolveTheme("light")).toBe("light");
    expect(resolveTheme("dark")).toBe("dark");
    Object.defineProperty(window, "matchMedia", {
      writable: true,
      value: vi.fn().mockReturnValue({
        matches: true,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      }),
    });
    expect(resolveTheme("system")).toBe("dark");
  });

  it("toggles themes and triggers ViewTransition sweep when supported", async () => {
    const startViewTransition = vi.fn((cb: () => void) => {
      cb();
      return { finished: Promise.resolve() };
    });
    Object.defineProperty(document, "startViewTransition", {
      configurable: true,
      value: startViewTransition,
    });
    Object.defineProperty(window, "matchMedia", {
      writable: true,
      value: vi.fn().mockReturnValue({
        matches: false,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      }),
    });

    const { result } = renderHook(() => useTheme());
    act(() => result.current.setPref("light"));
    expect(result.current.resolved).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(startViewTransition).toHaveBeenCalledTimes(1);

    act(() => result.current.toggle());
    expect(result.current.resolved).toBe("dark");
    expect(window.localStorage.getItem("numera.themePref")).toBe("dark");
  });
});

function Probe() {
  const app = useApp();
  return (
    <div>
      <span data-testid="ready">{String(app.ready)}</span>
      <span data-testid="auth">{String(app.authRequired)}</span>
      <span data-testid="error">{app.startupError ?? ""}</span>
      <span data-testid="count">{app.profiles.length}</span>
      <span data-testid="view">{app.view}</span>
      <span data-testid="cmd">{String(app.commandOpen)}</span>
      <span data-testid="sidebar">{String(app.sidebarCollapsed)}</span>
      <span data-testid="sel">{app.selectedIds.size}</span>
      <span data-testid="toasts">{app.toasts.length}</span>
      <span data-testid="toast-messages">{app.toasts.map((t) => t.text).join("|")}</span>
      <span data-testid="editor">{app.editorDraft?.name ?? ""}</span>
      <button type="button" onClick={() => app.openNewProfile()}>
        new
      </button>
      <button type="button" onClick={() => app.openEditProfile(SAMPLE_PROFILE)}>
        edit
      </button>
      <button type="button" onClick={() => app.closeEditor()}>
        close
      </button>
      <button type="button" onClick={() => void app.createMultipleProfiles(2)}>
        multi
      </button>
      <button
        type="button"
        onClick={() => void app.saveEditorProfile({ ...SAMPLE_PROFILE, _new: true })}
      >
        save-new
      </button>
      <button
        type="button"
        onClick={() => void app.saveEditorProfile({ ...SAMPLE_PROFILE, _new: false })}
      >
        save-edit
      </button>
      <button
        type="button"
        onClick={() => void app.updateProfileField("prof-1", { name: "Updated" }, "Saved")}
      >
        patch
      </button>
      <button type="button" onClick={() => void app.launchProfile("prof-1")}>
        launch
      </button>
      <button type="button" onClick={() => void app.stopProfile("prof-1")}>
        stop
      </button>
      <button type="button" onClick={() => void app.deleteProfile("prof-1")}>
        del
      </button>
      <button type="button" onClick={() => void app.cloneProfile("prof-1")}>
        clone
      </button>
      <button type="button" onClick={() => app.toggleSidebar()}>
        side
      </button>
      <button type="button" onClick={() => app.setColumns(["tags", "os"])}>
        cols
      </button>
      <button type="button" onClick={() => app.toggleSelect("prof-1")}>
        sel-one
      </button>
      <button type="button" onClick={() => app.selectAll(["prof-1", "prof-2"])}>
        sel-all
      </button>
      <button type="button" onClick={() => app.clearSelection()}>
        sel-clr
      </button>
      <button type="button" onClick={() => app.setView("proxies")}>
        go-proxies
      </button>
      <button type="button" onClick={() => app.notify("hello")}>
        toast
      </button>
      <button type="button" onClick={() => app.dismissToast(app.toasts[0]?.id ?? 0)}>
        dismiss
      </button>
      <button
        type="button"
        onClick={() =>
          app.askConfirm({ title: "T", description: "D", confirmLabel: "Go", onConfirm: vi.fn() })
        }
      >
        ask
      </button>
      <button type="button" onClick={() => app.closeConfirm()}>
        unask
      </button>
      <button type="button" onClick={() => void app.refreshProxies()}>
        r-px
      </button>
      <button type="button" onClick={() => void app.refreshTrash()}>
        r-tr
      </button>
      <button type="button" onClick={() => void app.refreshExtensions()}>
        r-ex
      </button>
    </div>
  );
}

describe("lib/store", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    mockApi.getHealth.mockResolvedValue({ ok: true, version: "0.10.0" });
    mockApi.getConfig.mockResolvedValue({ folders: ["Default"] });
    mockApi.listProfiles.mockResolvedValue([SAMPLE_PROFILE]);
    mockApi.listProxies.mockResolvedValue([]);
    mockApi.listExtensions.mockResolvedValue({ extensions: [] });
    mockApi.listTrash.mockResolvedValue({ profiles: [] });
  });

  it("throws when useApp is used outside AppProvider", () => {
    const spy = vi.spyOn(console, "error").mockImplementation(() => {});
    expect(() => renderHook(() => useApp())).toThrow(/AppProvider/);
    spy.mockRestore();
  });

  it("loads data and runs profile/UI actions", async () => {
    render(
      <AppProvider>
        <Probe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("ready")).toHaveTextContent("true"));
    expect(screen.getByTestId("count")).toHaveTextContent("1");

    for (const label of [
      "new",
      "edit",
      "close",
      "multi",
      "save-new",
      "save-edit",
      "patch",
      "launch",
      "stop",
      "del",
      "clone",
      "side",
      "cols",
      "sel-one",
      "sel-all",
      "sel-clr",
      "go-proxies",
      "toast",
      "dismiss",
      "ask",
      "unask",
      "r-px",
      "r-tr",
      "r-ex",
    ]) {
      fireEvent.click(screen.getByRole("button", { name: label }));
    }

    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalled());
    expect(mockApi.updateProfile).toHaveBeenCalled();
    expect(mockApi.launchProfile).toHaveBeenCalledWith("prof-1");
    expect(mockApi.stopProfile).toHaveBeenCalledWith("prof-1");
    expect(mockApi.deleteProfile).toHaveBeenCalledWith("prof-1", false);
    expect(screen.getByTestId("view")).toHaveTextContent("proxies");
    expect(screen.getByTestId("sidebar")).toHaveTextContent("true");

    fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    expect(screen.getByTestId("cmd")).toHaveTextContent("true");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.getByTestId("cmd")).toHaveTextContent("false");
  });

  it("refreshes profiles after a partially successful bulk creation", async () => {
    render(
      <AppProvider>
        <Probe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("count")).toHaveTextContent("1"));
    const created = { ...SAMPLE_PROFILE, id: "prof-new", name: "profile 2" };
    mockApi.createProfile
      .mockResolvedValueOnce(created)
      .mockRejectedValueOnce(new Error("second create failed"));
    mockApi.listProfiles.mockResolvedValueOnce([SAMPLE_PROFILE, created]);

    fireEvent.click(screen.getByRole("button", { name: "multi" }));
    await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByTestId("count")).toHaveTextContent("2"));
    expect(mockApi.listProfiles).toHaveBeenCalledTimes(2);
    expect(screen.getByTestId("toast-messages")).toHaveTextContent(
      "Created 1 of 2 profiles. second create failed",
    );
  });

  it("handles 401 authRequired, startup error, and window.numeraError", async () => {
    mockApi.getHealth.mockRejectedValueOnce(new ApiError("Unauthorized", 401));
    const { unmount } = render(
      <AppProvider>
        <Probe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("auth")).toHaveTextContent("true"));
    unmount();

    mockApi.getHealth.mockRejectedValueOnce(new Error("offline"));
    render(
      <AppProvider>
        <Probe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("error")).toHaveTextContent("offline"));
    act(() => window.numeraError?.("bridge boom"));
    expect(screen.getByTestId("error")).toHaveTextContent("bridge boom");
  });
});
