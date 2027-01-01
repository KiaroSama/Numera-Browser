import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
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
it("keeps the complete note draft when clicking to reposition the caret", async () => {
  render(<NumeraApp />);
  const row = (await screen.findByText("Paypal BE")).closest("[data-index]") as HTMLElement;
  fireEvent.click(within(row).getByText("Primary checkout profile"));
  const input = screen.getByDisplayValue("Primary checkout profile") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "Edited synthetic note" } });
  expect(input.value).toBe("Edited synthetic note");
  fireEvent.click(input);
  expect(input.value).toBe("Edited synthetic note");
  fireEvent.click(input.parentElement!);
  expect(input.value).toBe("Edited synthetic note");
  fireEvent.blur(input);
  await waitFor(() =>
    expect(api.updateProfile).toHaveBeenCalledWith("prof-1", { notes: "Edited synthetic note" }),
  );
  expect(api.updateProfile).toHaveBeenCalledTimes(1);
  const other = (await screen.findByText("Shop US")).closest("[data-index]") as HTMLElement;
  fireEvent.click(within(other).getByText("Primary checkout profile"));
  const otherInput = within(other).getByDisplayValue(
    "Primary checkout profile",
  ) as HTMLInputElement;
  expect(otherInput.value).toBe("Primary checkout profile");
  fireEvent.change(otherInput, { target: { value: "Other synthetic note" } });
  fireEvent.keyDown(otherInput, { key: "Enter" });
  await waitFor(() =>
    expect(api.updateProfile).toHaveBeenCalledWith("prof-2", { notes: "Other synthetic note" }),
  );
  expect(api.updateProfile).toHaveBeenCalledTimes(2);
});
