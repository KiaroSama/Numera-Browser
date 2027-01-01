import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { SAMPLE_PROXY } from "@/test/fixtures";
import { ProxiesView } from "./ProxiesView";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

describe("proxy pool selection", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("does not target a selected proxy that leaves the Errors tab after a successful test", async () => {
    const recovering = {
      ...SAMPLE_PROXY,
      id: "px-recovering",
      label: "Recovering",
      status: "failed",
    };
    const failing = { ...SAMPLE_PROXY, id: "px-failing", label: "Still failing", status: "failed" };
    vi.mocked(api.listProxies).mockResolvedValue([recovering, failing]);
    vi.mocked(api.testProxies).mockResolvedValue({ tested: 1, ok: 1 });
    render(
      <Tooltip.Provider>
        <AppProvider>
          <ProxiesView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await screen.findByText("Recovering");
    fireEvent.click(screen.getByRole("button", { name: "Errors" }));
    const row = screen.getByRole("row", { name: /Recovering/ });
    fireEvent.click(within(row).getByRole("checkbox"));
    expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();

    vi.mocked(api.listProxies).mockResolvedValue([{ ...recovering, status: "ok" }, failing]);
    fireEvent.click(screen.getByRole("button", { name: "Test (1)" }));
    await waitFor(() => expect(screen.queryByText("Recovering")).not.toBeInTheDocument());
    expect(api.testProxies).toHaveBeenNthCalledWith(1, ["px-recovering"]);
    expect(screen.queryByRole("button", { name: "Delete" })).not.toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Archive" })).toHaveLength(1);

    vi.mocked(api.testProxies).mockResolvedValue({ tested: 1, ok: 0 });
    fireEvent.click(screen.getByRole("button", { name: "Test all" }));
    await waitFor(() => expect(api.testProxies).toHaveBeenNthCalledWith(2, ["px-failing"]));
    expect(api.deleteProxies).not.toHaveBeenCalled();
    expect(api.archiveProxies).not.toHaveBeenCalled();
  });
  it("keeps a still-visible selected error as the sole archive target after refresh", async () => {
    const recovering = {
      ...SAMPLE_PROXY,
      id: "px-recovering",
      label: "Recovering",
      status: "failed",
    };
    const failing = { ...SAMPLE_PROXY, id: "px-failing", label: "Still failing", status: "failed" };
    vi.mocked(api.listProxies).mockResolvedValue([recovering, failing]);
    vi.mocked(api.testProxies).mockResolvedValue({ tested: 2, ok: 1 });
    vi.mocked(api.archiveProxies).mockResolvedValue({ ok: true });
    render(
      <Tooltip.Provider>
        <AppProvider>
          <ProxiesView />
        </AppProvider>
      </Tooltip.Provider>,
    );
    await screen.findByText("Recovering");
    fireEvent.click(screen.getByRole("button", { name: "Errors" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Select all proxies" }));

    vi.mocked(api.listProxies).mockResolvedValue([{ ...recovering, status: "ok" }, failing]);
    fireEvent.click(screen.getByRole("button", { name: "Test (2)" }));
    await waitFor(() => expect(screen.queryByText("Recovering")).not.toBeInTheDocument());
    expect(screen.getByRole("button", { name: "Test (1)" })).toBeInTheDocument();

    const archiveButtons = screen.getAllByRole("button", { name: "Archive" });
    expect(archiveButtons).toHaveLength(2);
    vi.mocked(api.listProxies).mockResolvedValue([
      { ...recovering, status: "ok" },
      { ...failing, archived: true },
    ]);
    fireEvent.click(archiveButtons[1]);
    await waitFor(() => expect(api.archiveProxies).toHaveBeenCalledWith(["px-failing"], true));
  });
});
