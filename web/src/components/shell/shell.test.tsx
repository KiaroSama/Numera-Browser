import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { LockedScreen, StartupErrorScreen } from "@/components/shell/AuthScreens";
import {
  Badge,
  Button,
  Dialog,
  Hint,
  Input,
  Segmented,
  Select,
  Spinner,
  Switch,
  Textarea,
  Tooltip,
} from "@/components/ui/primitives";
import { AppProvider } from "@/lib/store";

vi.mock("@/api/endpoints", async () => {
  const { createMockApi } = await import("@/test/fixtures");
  return { api: createMockApi() };
});
const mockApi = vi.mocked(api);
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

describe("ui/primitives", () => {
  it("renders controls and triggers callbacks", () => {
    const onChange = vi.fn();
    const onSwitch = vi.fn();
    const onSeg = vi.fn();
    render(
      <Tooltip.Provider>
        <Button variant="primary" size="lg" loading>
          Save
        </Button>
        <Button variant="danger" size="sm">
          Remove
        </Button>
        <Input aria-label="Name" onChange={onChange} />
        <Textarea aria-label="Notes" />
        <Select aria-label="Engine">
          <option value="cloak">Cloak</option>
        </Select>
        <Switch checked={false} onCheckedChange={onSwitch} label="Auto" />
        <Segmented
          value="noise"
          options={[
            { value: "noise", label: "Noise" },
            { value: "off", label: "Off" },
          ]}
          onChange={onSeg}
        />
        <Badge tone="ok">Healthy</Badge>
        <Hint label="Help tip">
          <span>Target</span>
        </Hint>
        <Spinner />
      </Tooltip.Provider>,
    );

    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.click(screen.getByRole("switch", { name: "Auto" }));
    expect(onSwitch).toHaveBeenCalledWith(true);
    fireEvent.click(screen.getByRole("radio", { name: "Off" }));
    expect(onSeg).toHaveBeenCalledWith("off");

    render(
      <Dialog open onOpenChange={vi.fn()} title="Demo" description="Sub">
        <span>Body</span>
      </Dialog>,
    );
    expect(screen.getByText("Demo")).toBeInTheDocument();
  });
});

describe("components/shell & NumeraApp", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    mockApi.getHealth.mockResolvedValue({ ok: true, version: "0.10.0" });
  });

  it("renders full shell, navigates sidebar views, opens command palette, and toggles theme", async () => {
    render(<NumeraApp />);
    await waitFor(() => expect(screen.getByText("Paypal BE")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: /Switch to (light|dark) theme/i }));
    fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    await waitFor(() =>
      expect(screen.getByPlaceholderText(/Search|Jump|command/i)).toBeInTheDocument(),
    );
    fireEvent.keyDown(window, { key: "Escape" });

    fireEvent.click(screen.getByRole("button", { name: "Proxies" }));
    await waitFor(() => expect(screen.getByText("Brussels")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    await waitFor(() => expect(screen.getByText("Default profile settings")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("button", { name: "Help & Donate" }));
    await waitFor(() => expect(screen.getByText("Support & Donate")).toBeInTheDocument());
  });

  it("renders LockedScreen and StartupErrorScreen", async () => {
    mockApi.getHealth.mockRejectedValueOnce(new ApiError("Unauthorized", 401));
    const { unmount } = render(
      <AppProvider>
        <LockedScreen />
      </AppProvider>,
    );
    fireEvent.change(screen.getByPlaceholderText(/bearer token/i), { target: { value: "tok" } });
    fireEvent.click(screen.getByRole("button", { name: "Unlock engine" }));
    await waitFor(() => expect(mockApi.getHealth).toHaveBeenCalled());
    unmount();

    mockApi.getHealth.mockClear();
    mockApi.getHealth.mockRejectedValueOnce(new Error("down"));
    render(
      <AppProvider>
        <StartupErrorScreen />
      </AppProvider>,
    );
    await waitFor(() => expect(screen.getByText("Engine unavailable")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Retry connection" }));
    await waitFor(() => expect(mockApi.getHealth).toHaveBeenCalledTimes(2));
  });
});
