import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import Page from "@/app/page";
import { SAMPLE_CONFIG, SAMPLE_PROFILE } from "@/test/fixtures";
import { AppProvider, useApp } from "./store";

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

function StoreProbe() {
  const app = useApp();
  return (
    <div>
      <span data-testid="ready">{String(app.ready)}</span>
      <span data-testid="auth">{String(app.authRequired)}</span>
      <span data-testid="online">{String(app.engineOnline)}</span>
      <span data-testid="startup-error">{app.startupError ?? ""}</span>
      <span data-testid="profile-names">
        {app.profiles.map((profile) => profile.name).join("|")}
      </span>
      <span data-testid="folder-names">{(app.config.folders ?? []).join("|")}</span>
      <span data-testid="toasts">{app.toasts.map((t) => t.text).join("|")}</span>
      <span data-testid="trash">{app.trash.length}</span>
      <span data-testid="exts">{app.extensions.length}</span>
      <button type="button" onClick={() => void app.createMultipleProfiles(1)}>
        multi
      </button>
      <button
        type="button"
        onClick={() => void app.saveEditorProfile({ ...SAMPLE_PROFILE, _new: true })}
      >
        save-new
      </button>
      <button type="button" onClick={() => void app.updateProfileField("prof-1", { name: "x" })}>
        upd
      </button>
      <button type="button" onClick={() => void app.launchProfile("prof-1")}>
        run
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
      <button type="button" onClick={() => void app.cloneProfile("missing")}>
        clone-miss
      </button>
      <button type="button" onClick={() => void app.refreshTrash()}>
        r-trash
      </button>
      <button type="button" onClick={() => void app.refreshExtensions()}>
        r-ext
      </button>
      <button type="button" onClick={() => void app.refreshProxies()}>
        r-px
      </button>
      <button type="button" onClick={() => void app.refreshAll()}>
        r-all
      </button>
      {app.toasts.map((t) =>
        t.undo ? (
          <button key={t.id} type="button" onClick={t.undo}>
            run-undo
          </button>
        ) : null,
      )}
    </div>
  );
}

describe("store error and alternate payload branches", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("renders app/page.tsx default export", async () => {
    render(<Page />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());
  });

  it.each(["getConfig", "listProfiles"] as const)(
    "shows a retryable error when essential %s rejects",
    async (endpoint) => {
      mockApi[endpoint].mockRejectedValueOnce(new ApiError("Fixture backend unavailable", 503));
      render(<Page />);

      expect(
        await screen.findByRole("heading", { name: "Engine unavailable" }),
      ).toBeInTheDocument();
      expect(screen.getByText("Fixture backend unavailable")).toBeInTheDocument();
      expect(screen.queryByText("Paypal BE")).not.toBeInTheDocument();

      fireEvent.click(screen.getByRole("button", { name: "Retry connection" }));
      expect(await screen.findByText("Paypal BE")).toBeInTheDocument();
      expect(screen.queryByText("Fixture backend unavailable")).not.toBeInTheDocument();
    },
  );

  it("preserves both previous essential snapshots when either refreshed endpoint rejects", async () => {
    render(
      <AppProvider>
        <StoreProbe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("ready")).toHaveTextContent("true"));
    const originalProfiles = screen.getByTestId("profile-names").textContent;
    const originalFolders = screen.getByTestId("folder-names").textContent;

    mockApi.getConfig.mockRejectedValueOnce(new ApiError("Fixture config failed", 503));
    mockApi.listProfiles.mockResolvedValueOnce([
      { ...SAMPLE_PROFILE, name: "New fixture profile" },
    ]);
    fireEvent.click(screen.getByRole("button", { name: "r-all" }));
    await waitFor(() =>
      expect(screen.getByTestId("startup-error")).toHaveTextContent("Fixture config failed"),
    );
    expect(screen.getByTestId("online")).toHaveTextContent("false");
    expect(screen.getByTestId("profile-names").textContent).toBe(originalProfiles);
    expect(screen.getByTestId("folder-names").textContent).toBe(originalFolders);

    mockApi.getConfig.mockResolvedValueOnce({ ...SAMPLE_CONFIG, folders: ["New fixture folder"] });
    mockApi.listProfiles.mockRejectedValueOnce(new ApiError("Fixture profiles failed", 503));
    fireEvent.click(screen.getByRole("button", { name: "r-all" }));
    await waitFor(() =>
      expect(screen.getByTestId("startup-error")).toHaveTextContent("Fixture profiles failed"),
    );
    expect(screen.getByTestId("online")).toHaveTextContent("false");
    expect(screen.getByTestId("profile-names").textContent).toBe(originalProfiles);
    expect(screen.getByTestId("folder-names").textContent).toBe(originalFolders);
  });

  it("keeps the profile workspace usable when optional endpoints reject", async () => {
    mockApi.listProxies.mockRejectedValueOnce(new ApiError("Fixture proxies unavailable", 503));
    mockApi.listExtensions.mockRejectedValueOnce(
      new ApiError("Fixture extensions unavailable", 503),
    );
    mockApi.listTrash.mockRejectedValueOnce(new ApiError("Fixture trash unavailable", 503));
    render(<Page />);
    expect(await screen.findByText("Paypal BE")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "Engine unavailable" })).not.toBeInTheDocument();
  });

  it("handles API rejections across every store mutation and undo restore", async () => {
    render(
      <AppProvider>
        <StoreProbe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("ready")).toHaveTextContent("true"));

    mockApi.createProfile.mockRejectedValueOnce(new Error("create fail"));
    fireEvent.click(screen.getByRole("button", { name: "multi" }));
    mockApi.createProfile.mockRejectedValueOnce(new Error("save fail"));
    fireEvent.click(screen.getByRole("button", { name: "save-new" }));
    mockApi.updateProfile.mockRejectedValueOnce(new Error("upd fail"));
    fireEvent.click(screen.getByRole("button", { name: "upd" }));
    mockApi.launchProfile.mockRejectedValueOnce(new Error("run fail"));
    fireEvent.click(screen.getByRole("button", { name: "run" }));
    mockApi.stopProfile.mockRejectedValueOnce(new Error("stop fail"));
    fireEvent.click(screen.getByRole("button", { name: "stop" }));
    mockApi.createProfile.mockRejectedValueOnce(new Error("clone fail"));
    fireEvent.click(screen.getByRole("button", { name: "clone" }));
    fireEvent.click(screen.getByRole("button", { name: "clone-miss" }));

    mockApi.deleteProfile.mockRejectedValueOnce(new Error("del fail"));
    fireEvent.click(screen.getByRole("button", { name: "del" }));
    await waitFor(() => expect(screen.getByTestId("toasts").textContent).toContain("del fail"));

    // Undo success and failure
    fireEvent.click(screen.getByRole("button", { name: "del" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "run-undo" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: "run-undo" }));
    await waitFor(() => expect(mockApi.restoreTrash).toHaveBeenCalled());

    mockApi.restoreTrash.mockRejectedValueOnce(new Error("restore fail"));
    fireEvent.click(screen.getByRole("button", { name: "run-undo" }));
    await waitFor(() => expect(mockApi.restoreTrash).toHaveBeenCalledTimes(2));
  });

  it("handles bare arrays, {items}, option errors, and 401 on config", async () => {
    mockApi.listTrash.mockResolvedValueOnce([
      { profile_id: "t1", name: "T1", deleted_at: "2026-12-30T00:00:00Z" },
    ]);
    mockApi.listExtensions.mockResolvedValueOnce({ items: [{ path: "/e1", name: "E1" }] });
    render(
      <AppProvider>
        <StoreProbe />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByTestId("trash")).toHaveTextContent("1"));
    expect(screen.getByTestId("exts")).toHaveTextContent("1");

    mockApi.listExtensions.mockResolvedValueOnce([{ path: "/e2", name: "E2" }]);
    fireEvent.click(screen.getByRole("button", { name: "r-ext" }));
    await waitFor(() => expect(screen.getByTestId("exts")).toHaveTextContent("1"));

    mockApi.listTrash.mockRejectedValueOnce(new Error("offline"));
    mockApi.listExtensions.mockRejectedValueOnce(new Error("offline"));
    mockApi.listProxies.mockRejectedValueOnce(new Error("offline"));
    fireEvent.click(screen.getByRole("button", { name: "r-trash" }));
    fireEvent.click(screen.getByRole("button", { name: "r-ext" }));
    fireEvent.click(screen.getByRole("button", { name: "r-px" }));

    mockApi.getConfig.mockRejectedValueOnce(new ApiError("No auth", 401));
    fireEvent.click(screen.getByRole("button", { name: "r-all" }));
    await waitFor(() => expect(screen.getByTestId("auth")).toHaveTextContent("true"));
  });
});
