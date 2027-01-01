import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "@/api/endpoints";
import type { FleetResponse } from "@/core/api-types";
import { runFleetAction } from "./fleet";

vi.mock("@/api/endpoints", () => ({ api: { fleetSync: vi.fn() } }));

const mock = vi.mocked(api.fleetSync);
const good: FleetResponse = {
  action: "launch",
  outcome: "succeeded",
  exit_code: 0,
  summary: { total: 1, succeeded: 1, failed: 0, unknown: 0 },
  results: [{ profile_id: "qa-1", ok: true, error: null }],
};

beforeEach(() => mock.mockReset());

describe("fleet action receipt", () => {
  it("never claims success without a consistent count and terminal outcome", async () => {
    const refresh = vi.fn(async () => {});
    const notify = vi.fn();
    const malformed: Array<FleetResponse> = [
      { ...good, action: "stop" },
      { ...good, summary: { ...good.summary, total: 2 } },
      { ...good, summary: { ...good.summary, failed: -1 } },
      { ...good, summary: { ...good.summary, unknown: 0.5 } },
      { ...good, summary: { ...good.summary, succeeded: 0 } },
      { ...good, outcome: "outcome_unknown", exit_code: 4 },
    ];
    for (const response of malformed) {
      mock.mockResolvedValueOnce(response);
      await runFleetAction(["qa-1"], "start", refresh, notify);
    }
    expect(notify).toHaveBeenCalledTimes(malformed.length);
    expect(notify).toHaveBeenLastCalledWith(
      "Profile action outcome could not be confirmed. Check status before retrying.",
      true,
    );
    expect(refresh).toHaveBeenCalledTimes(malformed.length);
  });

  it("refreshes even after an interrupted request, without automatic replay", async () => {
    const refresh = vi.fn(async () => {
      throw new Error("refresh failed");
    });
    const notify = vi.fn();
    mock.mockRejectedValueOnce(new Error("fixture request interrupted"));
    await runFleetAction(["qa-1"], "start", refresh, notify);
    expect(mock).toHaveBeenCalledTimes(1);
    expect(refresh).toHaveBeenCalledTimes(1);
    expect(notify).toHaveBeenLastCalledWith(
      "Could not refresh profile status. Refresh before retrying.",
      true,
    );
  });

  it("does not submit an empty selection", async () => {
    const refresh = vi.fn(async () => {});
    const notify = vi.fn();
    await runFleetAction([], "stop", refresh, notify);
    expect(mock).not.toHaveBeenCalled();
    expect(refresh).not.toHaveBeenCalled();
    expect(notify).not.toHaveBeenCalled();
  });
});
