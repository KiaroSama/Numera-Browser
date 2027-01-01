import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import { NumeraApp } from "@/components/NumeraApp";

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
type CookieResult = Awaited<ReturnType<typeof api.getProfileCookies>>;

function deferred() {
  let resolve!: (value: CookieResult) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<CookieResult>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function drawer(name: string) {
  return within(screen.getByRole("complementary", { name: `Quick settings for ${name}` }));
}

async function open(name: string, id: string) {
  fireEvent.click(screen.getByText(name));
  await waitFor(() => expect(mockApi.getProfileCookies).toHaveBeenLastCalledWith(id));
  return drawer(name);
}

beforeEach(() => {
  vi.clearAllMocks();
  window.localStorage.clear();
});

it("hides another profile's cookie summary while loading and on failure", async () => {
  const next = deferred();
  mockApi.getProfileCookies
    .mockResolvedValueOnce([{ domain: "first.example" }, { domain: "first.example" }])
    .mockReturnValueOnce(next.promise);
  render(<NumeraApp />);
  await screen.findByText("Paypal BE");

  const first = await open("Paypal BE", "prof-1");
  expect(await first.findByText("first.example")).toBeInTheDocument();
  const second = await open("Shop US", "prof-2");
  expect(second.queryByText("first.example")).not.toBeInTheDocument();

  await act(async () => next.reject(new Error("Synthetic request failure")));
  expect(second.queryByText("first.example")).not.toBeInTheDocument();
  expect(second.queryByText("Cookies")).not.toBeInTheDocument();
});

it("starts a fresh cookie summary when reopening the same profile and ignores late responses", async () => {
  const next = deferred();
  const late = deferred();
  mockApi.getProfileCookies
    .mockResolvedValueOnce([{ domain: "old.example" }])
    .mockReturnValueOnce(next.promise)
    .mockReturnValueOnce(late.promise)
    .mockResolvedValueOnce([{ domain: "second.example" }]);
  render(<NumeraApp />);
  await screen.findByText("Paypal BE");

  const first = await open("Paypal BE", "prof-1");
  expect(await first.findByText("old.example")).toBeInTheDocument();
  fireEvent.click(first.getByRole("button", { name: "Close settings drawer" }));
  expect(screen.queryByRole("complementary", { name: /Quick settings/ })).not.toBeInTheDocument();

  const reopened = await open("Paypal BE", "prof-1");
  expect(mockApi.getProfileCookies).toHaveBeenCalledTimes(2);
  expect(reopened.queryByText("old.example")).not.toBeInTheDocument();
  await act(async () => next.resolve([{ domain: "new.example" }]));
  expect(await reopened.findByText("new.example")).toBeInTheDocument();

  fireEvent.click(reopened.getByRole("button", { name: "Close settings drawer" }));
  await open("Paypal BE", "prof-1");
  const second = await open("Shop US", "prof-2");
  expect(await second.findByText("second.example")).toBeInTheDocument();
  await act(async () => late.resolve([{ domain: "late.example" }]));
  expect(second.queryByText("late.example")).not.toBeInTheDocument();
  expect(second.getByText("second.example")).toBeInTheDocument();
});
