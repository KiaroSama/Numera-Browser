"use client";

import { lazy, Suspense, useEffect, useRef } from "react";
import { onBridgeReady, windowAction } from "@/api/client";
import { ImportProfilesModal } from "@/components/editor/PickerModals";
import { ProfileEditor } from "@/components/editor/ProfileEditor";
import { ProfilesView } from "@/components/profiles/ProfilesView";
import { QuickDrawer } from "@/components/profiles/QuickDrawer";
import { LockedScreen, StartupErrorScreen } from "@/components/shell/AuthScreens";
import { CommandPalette } from "@/components/shell/CommandPalette";
import { Sidebar } from "@/components/shell/Sidebar";
import { Titlebar } from "@/components/shell/Titlebar";
import { Toaster } from "@/components/shell/Toaster";
import { Button, Dialog, Spinner, Tooltip } from "@/components/ui/primitives";
import { AppProvider, useApp } from "@/lib/store";

const ProxiesView = lazy(() =>
  import("@/components/views/ProxiesView").then((m) => ({ default: m.ProxiesView })),
);
const ExtensionsView = lazy(() =>
  import("@/components/views/ExtensionsView").then((m) => ({ default: m.ExtensionsView })),
);
const EnginesScraplingView = lazy(() =>
  import("@/components/views/EnginesScraplingView").then((m) => ({
    default: m.EnginesScraplingView,
  })),
);
const AutomationView = lazy(() =>
  import("@/components/views/AutomationView").then((m) => ({ default: m.AutomationView })),
);
const WorkflowsView = lazy(() =>
  import("@/components/views/WorkflowsView").then((m) => ({ default: m.WorkflowsView })),
);
const FoldersView = lazy(() =>
  import("@/components/views/FoldersView").then((m) => ({ default: m.FoldersView })),
);
const HealthView = lazy(() =>
  import("@/components/views/HealthView").then((m) => ({ default: m.HealthView })),
);
const SettingsView = lazy(() =>
  import("@/components/views/SettingsView").then((m) => ({ default: m.SettingsView })),
);
const HelpDonateView = lazy(() =>
  import("@/components/views/HelpDonateView").then((m) => ({ default: m.HelpDonateView })),
);

function AppShell() {
  const { ready, authRequired, startupError, view, editorDraft, confirmState, closeConfirm } =
    useApp();
  const signaledReady = useRef(false);

  useEffect(() => {
    const sendReady = () => {
      if (signaledReady.current) {
        return;
      }
      void windowAction("ready").then((res) => {
        if (res) {
          signaledReady.current = true;
        }
      });
    };
    const raf = window.requestAnimationFrame(sendReady);
    const unsub = onBridgeReady(sendReady);
    return () => {
      window.cancelAnimationFrame(raf);
      unsub();
    };
  }, []);

  const mainContent = () => {
    if (!ready) {
      return (
        <div className="flex-1 flex items-center justify-center bg-canvas">
          <Spinner className="h-5 w-5" />
        </div>
      );
    }
    if (authRequired) {
      return <LockedScreen />;
    }
    if (startupError) {
      return <StartupErrorScreen />;
    }
    if (editorDraft) {
      return <ProfileEditor />;
    }

    const fallback = (
      <div className="flex-1 flex items-center justify-center bg-canvas">
        <Spinner className="h-5 w-5" />
      </div>
    );

    if (view === "profiles") {
      return (
        <div className="flex-1 flex min-w-0 h-full overflow-hidden">
          <ProfilesView />
          <QuickDrawer />
        </div>
      );
    }

    return (
      <Suspense fallback={fallback}>
        {view === "proxies" ? <ProxiesView /> : null}
        {view === "extensions" ? <ExtensionsView /> : null}
        {view === "engines" ? <EnginesScraplingView /> : null}
        {view === "automation" ? <AutomationView /> : null}
        {view === "workflows" ? <WorkflowsView /> : null}
        {view === "folders" ? <FoldersView /> : null}
        {view === "health" ? <HealthView /> : null}
        {view === "settings" ? <SettingsView /> : null}
        {view === "help" ? <HelpDonateView /> : null}
      </Suspense>
    );
  };

  return (
    <div className="h-screen w-screen flex flex-col bg-chrome text-ink-row overflow-hidden">
      <a href="#main-content" className="skip-link">
        Skip to content
      </a>
      <Titlebar />
      <div className="flex-1 flex min-h-0 overflow-hidden">
        <Sidebar />
        <main id="main-content" className="flex-1 flex min-w-0 min-h-0 overflow-hidden">
          {mainContent()}
        </main>
      </div>

      <CommandPalette />
      <ImportProfilesModal />
      <Toaster />

      <Dialog
        open={confirmState !== null}
        onOpenChange={(open) => {
          if (!open) {
            closeConfirm();
          }
        }}
        title={confirmState?.title ?? ""}
        description={confirmState?.description}
      >
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={closeConfirm}>
            Cancel
          </Button>
          <Button
            variant={confirmState?.danger ? "danger" : "primary"}
            onClick={() => {
              const fn = confirmState?.onConfirm;
              closeConfirm();
              if (fn) {
                void fn();
              }
            }}
          >
            {confirmState?.confirmLabel ?? "Confirm"}
          </Button>
        </div>
      </Dialog>
    </div>
  );
}

export function NumeraApp() {
  return (
    <Tooltip.Provider delayDuration={250}>
      <AppProvider>
        <AppShell />
      </AppProvider>
    </Tooltip.Provider>
  );
}
