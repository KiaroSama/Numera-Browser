import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { SAMPLE_PROFILE } from "@/test/fixtures";
import { EditorAdvancedTab } from "./EditorAdvancedTab";
import { EditorProbesPanel } from "./EditorProbesTab";
import {
  EditorBookmarksTab,
  EditorExtensionsTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "./EditorTabs";
import { FontsModal, ImportProfilesModal, LanguagesModal } from "./PickerModals";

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

describe("editor probes, tabs, and modals", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    URL.createObjectURL = vi.fn(() => "blob:mock");
    URL.revokeObjectURL = vi.fn();
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("runs every probe, export, CDP attach/copy/detach, and error path in EditorProbesPanel", async () => {
    mockApi.exportProfileCookies.mockResolvedValue({
      profile_id: "prof-1",
      format: "json",
      count: 1,
      content: "[]",
    });
    wrap(<EditorProbesPanel draft={{ ...SAMPLE_PROFILE, _new: false }} />);

    for (const label of ["Check IP", "Trust", "Align", "TLS", "DNS", "Warm now"]) {
      const btn = screen.getByRole("button", { name: label });
      await waitFor(() => expect(btn).toBeEnabled());
      fireEvent.click(btn);
    }
    await waitFor(() => expect(mockApi.warmupProfile).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: "Export JSON" }));
    fireEvent.click(screen.getByRole("button", { name: "Export Netscape" }));
    await waitFor(() => expect(mockApi.exportProfileCookies).toHaveBeenCalledTimes(2));

    fireEvent.click(screen.getByRole("switch", { name: "Headless mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Attach CDP" }));
    await waitFor(() => expect(screen.getByText(":9222")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Copy" }));
    fireEvent.click(screen.getByRole("button", { name: "Detach" }));
    await waitFor(() => expect(mockApi.stopProfile).toHaveBeenCalled());

    mockApi.checkProfileIp.mockRejectedValueOnce(new Error("ip fail"));
    fireEvent.click(screen.getByRole("button", { name: "Check IP" }));
    await waitFor(() => expect(screen.getByText(/ip fail/)).toBeInTheDocument());
  });

  it("handles unsaved _new draft guards in EditorProbesPanel", () => {
    wrap(<EditorProbesPanel draft={{ ...SAMPLE_PROFILE, _new: true }} />);
    fireEvent.click(screen.getByRole("button", { name: "Check IP" }));
    fireEvent.click(screen.getByRole("button", { name: "Export JSON" }));
    fireEvent.click(screen.getByRole("button", { name: "Attach CDP" }));
    expect(mockApi.checkProfileIp).not.toHaveBeenCalled();
  });

  it("updates fields across Overview, Proxy, Timezone, Extensions, Bookmarks, Geolocation", () => {
    const update = vi.fn();
    wrap(
      <>
        <EditorOverviewTab draft={SAMPLE_PROFILE} update={update} />
        <EditorProxyTab draft={SAMPLE_PROFILE} update={update} />
        <EditorTimezoneTab draft={SAMPLE_PROFILE} update={update} />
        <EditorExtensionsTab draft={SAMPLE_PROFILE} update={update} />
        <EditorBookmarksTab draft={SAMPLE_PROFILE} update={update} />
        <EditorGeolocationTab draft={SAMPLE_PROFILE} update={update} />
        <EditorAdvancedTab draft={SAMPLE_PROFILE} update={update} />
      </>,
    );

    const switches = screen.getAllByRole("switch");
    for (const sw of switches) {
      fireEvent.click(sw);
    }
    const radios = screen.getAllByRole("radio");
    for (const rd of radios.slice(0, 6)) {
      fireEvent.click(rd);
    }
    const textboxes = screen.getAllByRole("textbox");
    for (const tb of textboxes.slice(0, 6)) {
      fireEvent.change(tb, { target: { value: "updated" } });
    }
    const selects = screen.getAllByRole("combobox");
    for (const sel of selects.slice(0, 3)) {
      const firstVal = (sel as HTMLSelectElement).options[0]?.value ?? "";
      fireEvent.change(sel, { target: { value: firstVal } });
    }
    expect(update).toHaveBeenCalled();
  });

  it("searches, toggles, cancels, and saves in LanguagesModal & FontsModal", () => {
    const onSave = vi.fn();
    const onClose = vi.fn();
    const { unmount } = render(
      <Tooltip.Provider>
        <AppProvider>
          <LanguagesModal open onOpenChange={onClose} selected={["en-US"]} onSave={onSave} />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.change(screen.getByPlaceholderText("Search languages..."), {
      target: { value: "en" },
    });
    const cb = screen.getAllByRole("checkbox")[0];
    fireEvent.click(cb);
    fireEvent.click(cb);
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClose).toHaveBeenCalled();
    unmount();

    render(
      <Tooltip.Provider>
        <AppProvider>
          <FontsModal open onOpenChange={onClose} selected={["Arial"]} onSave={onSave} />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.change(screen.getByPlaceholderText("Search fonts..."), {
      target: { value: "a" },
    });
    const fcb = screen.getAllByRole("checkbox")[0];
    fireEvent.click(fcb);
    fireEvent.click(fcb);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onSave).toHaveBeenCalled();
  });

  it("exercises ImportProfilesModal safely when closed", () => {
    wrap(<ImportProfilesModal />);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
});
