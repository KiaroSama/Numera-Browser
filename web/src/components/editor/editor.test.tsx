import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { Tooltip } from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";
import { SAMPLE_PROFILE } from "@/test/fixtures";
import { EditorAdvancedTab } from "./EditorAdvancedTab";
import { EditorProbesPanel } from "./EditorProbesTab";
import {
  EditorBookmarksTab,
  EditorCookiesTab,
  EditorExtensionsTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "./EditorTabs";
import { FontsModal, ImportProfilesModal, LanguagesModal } from "./PickerModals";
import { ProfileSummary } from "./ProfileSummary";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
const mockApi = vi.mocked(api);
vi.mock("@/core", async (importOriginal) => ({
  ...(await importOriginal()),
  loadCore: vi.fn().mockResolvedValue(null),
}));

describe("components/editor", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("renders ProfileSummary and every editor tab", async () => {
    const update = vi.fn();
    render(
      <Tooltip.Provider>
        <AppProvider>
          <ProfileSummary draft={SAMPLE_PROFILE} />
          <EditorOverviewTab draft={SAMPLE_PROFILE} update={update} />
          <EditorProxyTab draft={SAMPLE_PROFILE} update={update} />
          <EditorTimezoneTab draft={SAMPLE_PROFILE} update={update} />
          <EditorExtensionsTab draft={SAMPLE_PROFILE} update={update} />
          <EditorBookmarksTab draft={SAMPLE_PROFILE} update={update} />
          <EditorGeolocationTab draft={SAMPLE_PROFILE} update={update} />
          <EditorCookiesTab draft={SAMPLE_PROFILE} />
          <EditorAdvancedTab draft={SAMPLE_PROFILE} update={update} />
          <EditorProbesPanel draft={SAMPLE_PROFILE} />
        </AppProvider>
      </Tooltip.Provider>,
    );

    await waitFor(() => expect(screen.getAllByText(/Paypal BE/i).length).toBeGreaterThan(0));
    fireEvent.click(screen.getByRole("button", { name: /Check IP/i }));
    await waitFor(() => expect(mockApi.checkProfileIp).toHaveBeenCalled());

    const trustBtn = screen.queryByRole("button", { name: /Trust/i });
    if (trustBtn) {
      fireEvent.click(trustBtn);
      await waitFor(() => expect(mockApi.trustProfile).toHaveBeenCalled());
    }
    const tlsBtn = screen.queryByRole("button", { name: /TLS/i });
    if (tlsBtn) {
      fireEvent.click(tlsBtn);
      await waitFor(() => expect(mockApi.probeTls).toHaveBeenCalled());
    }
    const dnsBtn = screen.queryByRole("button", { name: /DNS/i });
    if (dnsBtn) {
      fireEvent.click(dnsBtn);
      await waitFor(() => expect(mockApi.probeDns).toHaveBeenCalled());
    }
  });

  it("renders LanguagesModal, FontsModal, and ImportProfilesModal", () => {
    const onSaveLangs = vi.fn();
    const onSaveFonts = vi.fn();
    const first = render(
      <Tooltip.Provider>
        <AppProvider>
          <LanguagesModal open onOpenChange={vi.fn()} selected={["en-US"]} onSave={onSaveLangs} />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onSaveLangs).toHaveBeenCalled();
    first.unmount();

    const second = render(
      <Tooltip.Provider>
        <AppProvider>
          <FontsModal open onOpenChange={vi.fn()} selected={["Arial"]} onSave={onSaveFonts} />
        </AppProvider>
      </Tooltip.Provider>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onSaveFonts).toHaveBeenCalled();
    second.unmount();

    render(
      <Tooltip.Provider>
        <AppProvider>
          <ImportProfilesModal />
        </AppProvider>
      </Tooltip.Provider>,
    );
  });
});
