import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";
import { SAMPLE_CONFIG, SAMPLE_PROFILE, RUNNING_PROFILE } from "@/test/fixtures";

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

async function openWorkspace() {
  render(<NumeraApp />);
  await screen.findByText("Fixture default");
  const nav = within(screen.getByRole("complementary", { name: "Primary navigation" }));
  return {
    globalNav: nav.getByRole("button", { name: "All profiles" }),
    globalFolder: nav.getByRole("button", { name: "All profiles2" }),
    namedFolder: nav.getByRole("button", { name: "All profiles1" }),
    defaultFolder: nav.getByRole("button", { name: "Default1" }),
  };
}

async function createOne(folder: string) {
  fireEvent.click(screen.getByRole("button", { name: "Add profile" }));
  expect(screen.getByRole("combobox", { name: "Profile folder" })).toHaveValue(folder);
  fireEvent.click(screen.getByRole("button", { name: "Create Profile" }));
  await screen.findByRole("button", { name: "Search profiles" });
  expect(mockApi.createProfile).toHaveBeenLastCalledWith(expect.objectContaining({ folder }));
}

async function createTwo(folder: string) {
  mockApi.createProfile.mockClear();
  fireEvent.keyDown(screen.getByRole("button", { name: "More profile creation options" }), {
    key: "ArrowDown",
  });
  fireEvent.change(
    await screen.findByRole("spinbutton", { name: "Number of profiles to create" }),
    {
      target: { value: "2" },
    },
  );
  fireEvent.click(screen.getByRole("button", { name: "Add multiple profiles" }));
  await waitFor(() => expect(mockApi.createProfile).toHaveBeenCalledTimes(2));
  for (const [payload] of mockApi.createProfile.mock.calls) {
    expect(payload).toEqual(expect.objectContaining({ folder }));
  }
}

describe("Profile folder scope", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    mockApi.getConfig.mockResolvedValue({ ...SAMPLE_CONFIG, folders: ["Default", "All profiles"] });
    mockApi.listProfiles.mockResolvedValue([
      { ...SAMPLE_PROFILE, name: "Fixture default", folder: "Default", proxy: null },
      { ...RUNNING_PROFILE, name: "Fixture named folder", folder: "All profiles" },
    ]);
  });

  it("distinguishes a literal All profiles folder from either workspace-wide navigation control", async () => {
    const nav = await openWorkspace();
    expect(screen.getByText("Fixture named folder")).toBeInTheDocument();

    fireEvent.click(nav.namedFolder);
    expect(screen.getByText("Fixture named folder")).toBeInTheDocument();
    expect(screen.queryByText("Fixture default")).not.toBeInTheDocument();
    expect(nav.globalNav).not.toHaveClass("active");
    expect(nav.namedFolder).toHaveClass("bg-hover");
    expect(nav.globalFolder).not.toHaveClass("bg-hover");

    fireEvent.click(nav.globalFolder);
    expect(screen.getByText("Fixture named folder")).toBeInTheDocument();
    expect(screen.getByText("Fixture default")).toBeInTheDocument();

    fireEvent.click(nav.defaultFolder);
    expect(screen.queryByText("Fixture named folder")).not.toBeInTheDocument();
    expect(screen.getByText("Fixture default")).toBeInTheDocument();

    fireEvent.click(nav.globalNav);
    expect(screen.getByText("Fixture named folder")).toBeInTheDocument();
    expect(screen.getByText("Fixture default")).toBeInTheDocument();
    expect(within(screen.getByRole("banner")).getByText("All profiles")).toBeInTheDocument();
  });

  it("creates a single profile in the selected folder without changing global defaults", async () => {
    const nav = await openWorkspace();
    await createOne("Default");
    fireEvent.click(nav.namedFolder);
    await createOne("All profiles");
    fireEvent.click(nav.defaultFolder);
    await createOne("Default");
    fireEvent.click(nav.globalNav);
    await createOne("Default");
  });

  it("creates multiple profiles in the selected folder without changing global defaults", async () => {
    const nav = await openWorkspace();
    await createTwo("Default");
    fireEvent.click(nav.namedFolder);
    await createTwo("All profiles");
    fireEvent.click(nav.defaultFolder);
    await createTwo("Default");
    fireEvent.click(nav.globalNav);
    await createTwo("Default");
  });
});
