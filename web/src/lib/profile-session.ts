/** Only the engine's stopped and owned active session states allow a session action. */
export function profileSessionAction(status: string): {
  action: "run" | "stop" | null;
  label: string;
  menuLabel: string;
  statusLabel: string;
} {
  switch (status) {
    case "stopped":
      return { action: "run", label: "Run", menuLabel: "Run profile", statusLabel: "ready" };
    case "running":
      return { action: "stop", label: "Stop", menuLabel: "Stop profile", statusLabel: "running" };
    case "starting":
      return {
        action: "stop",
        label: "Cancel start",
        menuLabel: "Cancel start",
        statusLabel: "starting",
      };
    case "stopping":
      return { action: null, label: "Stopping", menuLabel: "Stopping", statusLabel: "stopping" };
    case "busy":
      return { action: null, label: "Busy", menuLabel: "Busy", statusLabel: "busy" };
    default:
      return {
        action: null,
        label: "Unavailable",
        menuLabel: "Unavailable",
        statusLabel: "unknown",
      };
  }
}
