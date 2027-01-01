import { api } from "@/api/endpoints";
import type { FleetResponse } from "@/core/api-types";
import { errorMessage } from "@/lib/utils";

type Intent = "start" | "stop";

function fleetResultMessage(
  result: FleetResponse,
  count: number,
  action: Intent,
): { message: string; error: boolean } {
  const verb = action === "start" ? "Started" : "Stopped";
  const expected = action === "start" ? "launch" : "stop";
  const summary = result?.summary;
  if (
    !summary ||
    result.action !== expected ||
    summary.total !== count ||
    ![summary.succeeded, summary.failed, summary.unknown].every(
      (n) => Number.isSafeInteger(n) && n >= 0,
    ) ||
    summary.succeeded + summary.failed + summary.unknown !== count ||
    (summary.succeeded === count && (result.outcome !== "succeeded" || result.exit_code !== 0))
  ) {
    return {
      message: "Profile action outcome could not be confirmed. Check status before retrying.",
      error: true,
    };
  }
  if (summary.succeeded === count) {
    return { message: `${verb} ${count} profile(s).`, error: false };
  }
  return {
    message: `${verb} ${summary.succeeded} of ${count} profiles (${summary.failed} failed, ${summary.unknown} outcome unknown).`,
    error: true,
  };
}

export async function runFleetAction(
  ids: Array<string>,
  action: Intent,
  refreshProfiles: () => Promise<void>,
  notify: (message: string, error?: boolean) => void,
): Promise<void> {
  if (!ids.length) {
    return;
  }
  try {
    const result = await api.fleetSync(ids, action);
    const { message, error } = fleetResultMessage(result, ids.length, action);
    notify(message, error);
  } catch (error) {
    notify(errorMessage(error, `Could not ${action} profiles.`), true);
  }
  // A mixed result or interrupted response may still have changed some profile states.
  try {
    await refreshProfiles();
  } catch {
    notify("Could not refresh profile status. Refresh before retrying.", true);
  }
}
