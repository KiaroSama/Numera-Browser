"use client";

import { useCallback, useEffect, useState } from "react";
import { RefreshCw, ShieldCheck } from "lucide-react";
import { bridgeGet, bridgePost, getDesktopBridge } from "@/api/client";
import { api } from "@/api/endpoints";
import { Badge, Button, Dialog, Switch } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

interface DesktopUpdateStatus {
  state?: string;
  progress?: number;
  message?: string;
  offer?: {
    id?: string;
    version?: string;
    notes?: string;
  } | null;
}

interface ReleasePrefs {
  app_auto_update: boolean;
  browser_core_auto_update: boolean;
  clean_old_versions_on_update: boolean;
}

interface ReleaseReport {
  channel?: string;
  state?: string;
  offerId?: string;
  app?: {
    current_version?: string;
    latest_version?: string;
    update_available?: boolean | null;
  };
  browsers?: Array<{
    name?: string;
    current?: string;
    latest?: string;
    update_available?: boolean;
  }>;
}

const PREF_LABELS: Array<{ key: keyof ReleasePrefs; label: string }> = [
  { key: "app_auto_update", label: "Automatically check for app updates" },
  { key: "browser_core_auto_update", label: "Automatically check for browser core updates" },
  { key: "clean_old_versions_on_update", label: "Remove previous versions after updating" },
];

export function UpdatesPanel() {
  const { notify } = useApp();
  const [desktopStatus, setDesktopStatus] = useState<DesktopUpdateStatus | null>(null);
  const [prefs, setPrefs] = useState<ReleasePrefs | null>(null);
  const [prefsError, setPrefsError] = useState(false);
  const [report, setReport] = useState<ReleaseReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [approvalOpen, setApprovalOpen] = useState(false);
  const [pendingApply, setPendingApply] = useState<"all" | "app" | "browsers" | null>(null);

  const pollDesktop = useCallback(async () => {
    const status = await bridgeGet<DesktopUpdateStatus>("/status");
    if (status) {
      setDesktopStatus(status);
    }
    return status;
  }, []);

  useEffect(() => {
    let active = true;
    let timer = 0;

    api
      .getUpdatePreferences()
      .then((raw) => {
        if (!active) {
          return;
        }
        setPrefs({
          app_auto_update: Boolean(raw.app_auto_update),
          browser_core_auto_update: Boolean(raw.browser_core_auto_update),
          clean_old_versions_on_update: Boolean(raw.clean_old_versions_on_update),
        });
        setPrefsError(false);
      })
      .catch(() => {
        if (active) {
          setPrefsError(true);
        }
      });

    const loop = async () => {
      const status = await pollDesktop();
      if (!active) {
        return;
      }
      const fast =
        status?.state === "downloading" ||
        status?.state === "installing" ||
        status?.state === "checking";
      timer = window.setTimeout(
        () => {
          void loop();
        },
        fast ? 1000 : 15_000,
      );
    };
    void loop();

    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [pollDesktop]);

  const togglePref = async (key: keyof ReleasePrefs) => {
    if (!prefs) {
      return;
    }
    const next: ReleasePrefs = { ...prefs, [key]: !prefs[key] };
    if (next[key] && key !== "clean_old_versions_on_update" && !getDesktopBridge()) {
      notify("Open the desktop app to authorize this update change.", true);
      return;
    }
    try {
      const saved = await api.saveUpdatePreferences({
        app_auto_update: next.app_auto_update,
        browser_core_auto_update: next.browser_core_auto_update,
        clean_old_versions_on_update: next.clean_old_versions_on_update,
      });
      setPrefs({
        app_auto_update: Boolean(saved.app_auto_update),
        browser_core_auto_update: Boolean(saved.browser_core_auto_update),
        clean_old_versions_on_update: Boolean(saved.clean_old_versions_on_update),
      });
      notify("Update preferences saved.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't save preferences."), true);
    }
  };

  const checkChannel = async (channel: "all" | "app" | "browsers") => {
    setBusy(true);
    try {
      const res = await api.checkUpdates(channel);
      setReport(res as ReleaseReport);
      await bridgePost("/check", {});
      await pollDesktop();
      notify("Update check complete.");
    } catch (error) {
      notify(errorMessage(error, "Update check failed."), true);
    } finally {
      setBusy(false);
    }
  };

  const approveDesktopOffer = async () => {
    const id = desktopStatus?.offer?.id ?? "";
    const isInstall = desktopStatus?.state === "ready" || desktopStatus?.state === "deferred";
    setApprovalOpen(false);
    const res = await bridgePost<DesktopUpdateStatus>(isInstall ? "/install" : "/download", {
      id,
      approve: true,
    });
    if (res) {
      setDesktopStatus(res);
      notify(isInstall ? "Installing approved update." : "Downloading approved update.");
    } else {
      notify("Open the desktop app to authorize this update change.", true);
    }
  };

  const applyRelease = async () => {
    const channel = pendingApply;
    setPendingApply(null);
    if (!channel) {
      return;
    }
    if (!getDesktopBridge()) {
      notify("Open the desktop app to authorize this update change.", true);
      return;
    }
    setBusy(true);
    try {
      await api.applyUpdates({
        channel,
        clean_old: prefs?.clean_old_versions_on_update ?? true,
        offerId: report?.offerId ?? "",
      });
      setReport(null);
      notify("Update applied.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't apply update."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-[20px] font-normal text-ink">Updates</h1>
        <p className="mt-1 text-[13px] text-ink-2">
          Check signed releases for the desktop app and browser cores. Profiles and local data stay
          preserved.
        </p>
      </div>

      {/* Preferences */}
      <div className="space-y-3 pb-4 border-b border-line-subtle">
        <h2 className="text-[14px] font-medium text-ink">Preferences</h2>
        {prefsError ? (
          <p className="text-[13px] text-ink-muted">
            Update preferences aren&apos;t available right now.
          </p>
        ) : prefs ? (
          <div className="space-y-3">
            {PREF_LABELS.map((item) => (
              <div key={item.key} className="flex items-center gap-3 text-[13px]">
                <Switch
                  checked={prefs[item.key]}
                  onCheckedChange={() => void togglePref(item.key)}
                  label={item.label}
                />
                <span className="text-ink-row">{item.label}</span>
              </div>
            ))}
          </div>
        ) : (
          <p className="text-[13px] text-ink-muted">Loading preferences…</p>
        )}
      </div>

      {/* Desktop bridge status */}
      {desktopStatus ? (
        <div className="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-line-subtle">
          <div className="space-y-1">
            <div className="flex items-center gap-2">
              <ShieldCheck className="h-4 w-4 text-accent-text" />
              <span className="text-[13px] text-ink">Desktop updater</span>
              <Badge tone="neutral">{desktopStatus.state ?? "idle"}</Badge>
            </div>
            {desktopStatus.offer?.version ? (
              <div className="text-[12px] text-ink-2">
                Available: v{desktopStatus.offer.version}
              </div>
            ) : null}
          </div>
          {desktopStatus.offer?.id ? (
            <div className="flex gap-2">
              <Button variant="primary" size="sm" onClick={() => setApprovalOpen(true)}>
                Review update
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={() =>
                  void bridgePost("/cancel", { id: desktopStatus.offer?.id ?? "" }).then(
                    () => void pollDesktop(),
                  )
                }
              >
                Cancel
              </Button>
            </div>
          ) : null}
        </div>
      ) : null}

      {/* Manual channel checks */}
      <div className="flex flex-wrap gap-2">
        <Button variant="primary" loading={busy} onClick={() => void checkChannel("all")}>
          <RefreshCw className="h-3.5 w-3.5" />
          Check all updates
        </Button>
        <Button variant="outline" disabled={busy} onClick={() => void checkChannel("app")}>
          Check app only
        </Button>
        <Button variant="outline" disabled={busy} onClick={() => void checkChannel("browsers")}>
          Check browser cores
        </Button>
      </div>

      {report ? (
        <div className="space-y-3 pt-2 border-t border-line-subtle text-[13px]">
          <div className="flex items-center justify-between">
            <span className="text-ink">
              Channel: <span className="font-mono text-[12px]">{report.channel ?? "all"}</span>
            </span>
            <Badge tone="neutral">{report.state ?? "checked"}</Badge>
          </div>
          {report.app ? (
            <div className="text-ink-2">
              App: {report.app.update_available ? "Update available" : "Up to date"}
              {report.app.latest_version ? ` (v${report.app.latest_version})` : ""}
            </div>
          ) : null}
          {report.offerId ? (
            <Button
              variant="accentOutline"
              size="sm"
              onClick={() =>
                setPendingApply((report.channel as "all" | "app" | "browsers") ?? "all")
              }
            >
              Apply update
            </Button>
          ) : null}
        </div>
      ) : null}

      <Dialog
        open={approvalOpen}
        onOpenChange={setApprovalOpen}
        title="Review desktop update"
        description={`Authorize ${desktopStatus?.state === "ready" ? "installing" : "downloading"} v${desktopStatus?.offer?.version ?? "latest"}.`}
      >
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => setApprovalOpen(false)}>
            Later
          </Button>
          <Button variant="primary" onClick={() => void approveDesktopOffer()}>
            Approve
          </Button>
        </div>
      </Dialog>

      <Dialog
        open={pendingApply !== null}
        onOpenChange={(open) => {
          if (!open) {
            setPendingApply(null);
          }
        }}
        title="Apply update?"
        description="Save your work and close browser windows before updating. The app may restart."
      >
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => setPendingApply(null)}>
            Cancel
          </Button>
          <Button variant="primary" onClick={() => void applyRelease()}>
            Apply update
          </Button>
        </div>
      </Dialog>
    </div>
  );
}
