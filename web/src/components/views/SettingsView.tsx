"use client";

import { ApiPanel } from "@/components/settings/ApiPanel";
import { CachePanel } from "@/components/settings/CachePanel";
import { UpdatesPanel } from "@/components/settings/UpdatesPanel";
import { Button, Input, Select, Switch } from "@/components/ui/primitives";
import { api } from "@/api/endpoints";
import type { SettingsTabId, ThemePref } from "@/core/types";
import { useApp } from "@/lib/store";
import { cn, errorMessage } from "@/lib/utils";

const SETTINGS_TABS: Array<{ id: SettingsTabId; label: string }> = [
  { id: "overview", label: "Overview" },
  { id: "default-profile", label: "Default profile settings" },
  { id: "updates", label: "Updates" },
  { id: "api", label: "API" },
  { id: "storage", label: "Cache" },
  { id: "about", label: "About" },
];

/**
 * GoLogin-exact flat single-pane Settings shell:
 * 239px left submenu with right-edge active indicator bar, ZERO bordered card boxes.
 */
export function SettingsView() {
  const {
    settingsTab,
    setSettingsTab,
    themePref,
    setThemePref,
    engineVersion,
    defaultProfile,
    setDefaultProfile,
    metadata,
    catalogs,
    notify,
  } = useApp();

  const saveDefaults = async () => {
    try {
      await api.saveConfig({ default_profile: defaultProfile });
      notify("Default profile settings saved.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't save defaults."), true);
    }
  };

  const resolutions = catalogs?.presets.desktopResolutions ?? [
    "1280x720",
    "1920x1080",
    "2560x1440",
    "3440x1440",
  ];

  return (
    <div className="flex-1 flex min-w-0 h-full bg-canvas overflow-hidden">
      <nav
        aria-label="Settings sections"
        className="w-[239px] shrink-0 h-full border-r border-line-subtle py-6 overflow-y-auto"
      >
        <div className="px-6 pb-3 text-[13px] font-medium text-ink">Settings</div>
        {SETTINGS_TABS.map((t) => {
          const active = settingsTab === t.id;
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => setSettingsTab(t.id)}
              className={cn(
                "w-full h-[40px] px-6 text-left text-[14px] leading-[40px] font-normal transition-colors cursor-pointer border-r-2",
                active
                  ? "bg-[var(--gl-set-active-bg)] text-[var(--gl-set-active-fg)] border-accent-text"
                  : "text-[var(--tx-body)] border-transparent hover:bg-hover/60 hover:text-ink",
              )}
            >
              {t.label}
            </button>
          );
        })}
      </nav>

      <div className="flex-1 overflow-y-auto px-12 py-8">
        <div className="max-w-[680px] space-y-6">
          {settingsTab === "overview" ? (
            <div className="space-y-6">
              <h1 className="text-[20px] font-normal text-ink">Overview</h1>
              <div className="grid grid-cols-[200px_240px] items-center gap-4 text-[13px]">
                <span className="text-ink-2">Interface theme</span>
                <Select
                  value={themePref}
                  aria-label="Interface theme"
                  onChange={(e) => setThemePref(e.target.value as ThemePref)}
                >
                  <option value="system">System</option>
                  <option value="light">Light</option>
                  <option value="dark">Dark</option>
                </Select>
              </div>
              <div className="grid grid-cols-[200px_1fr] items-center gap-4 text-[13px]">
                <span className="text-ink-2">Version</span>
                <span className="text-ink tabular-nums">Numera Browser v{engineVersion}</span>
              </div>
            </div>
          ) : null}

          {settingsTab === "default-profile" ? (
            <div className="space-y-6">
              <h1 className="text-[20px] font-normal text-ink">Default profile settings</h1>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 max-w-[480px]">
                <div className="space-y-1">
                  <label className="text-[12px] text-ink-2">Minimal screen resolution</label>
                  <Select
                    value={defaultProfile.minScreen}
                    onChange={(e) =>
                      setDefaultProfile((d) => ({ ...d, minScreen: e.target.value }))
                    }
                  >
                    {resolutions.map((r) => (
                      <option key={r} value={r}>
                        {r}
                      </option>
                    ))}
                  </Select>
                </div>
                <div className="space-y-1">
                  <label className="text-[12px] text-ink-2">Maximum screen resolution</label>
                  <Select
                    value={defaultProfile.maxScreen}
                    onChange={(e) =>
                      setDefaultProfile((d) => ({ ...d, maxScreen: e.target.value }))
                    }
                  >
                    {resolutions.map((r) => (
                      <option key={r} value={r}>
                        {r}
                      </option>
                    ))}
                  </Select>
                </div>
              </div>

              <div className="space-y-2">
                <div className="text-[12px] text-ink-2">Operating system</div>
                <div className="flex flex-wrap gap-1.5">
                  {metadata.osPresets.map((p) => {
                    const active = defaultProfile.osPreset === p.id;
                    return (
                      <button
                        key={p.id}
                        type="button"
                        onClick={() => setDefaultProfile((d) => ({ ...d, osPreset: p.id }))}
                        className={cn(
                          "h-[32px] px-3 rounded-[4px] border text-[12px] cursor-pointer",
                          active
                            ? "border-accent-text/70 bg-accent-dim text-accent-text"
                            : "border-control text-ink-2 hover:bg-hover",
                        )}
                      >
                        {p.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="space-y-1 max-w-[360px]">
                <label className="text-[12px] text-ink-2">Profile name</label>
                <Input
                  value={defaultProfile.nameTemplate}
                  onChange={(e) =>
                    setDefaultProfile((d) => ({ ...d, nameTemplate: e.target.value }))
                  }
                />
              </div>

              <div className="pt-4 border-t border-line-subtle space-y-4">
                <h2 className="text-[14px] font-medium text-ink">Proxy &amp; Location</h2>
                <div className="flex items-center gap-3 text-[13px]">
                  <Switch
                    checked={defaultProfile.disableImages}
                    onCheckedChange={(v) => setDefaultProfile((d) => ({ ...d, disableImages: v }))}
                    label="Disable image loading"
                  />
                  <span className="text-ink">Disable image loading</span>
                </div>
                <div className="flex items-center gap-3 text-[13px]">
                  <Switch
                    checked={defaultProfile.disableVideoAutoplay}
                    onCheckedChange={(v) =>
                      setDefaultProfile((d) => ({ ...d, disableVideoAutoplay: v }))
                    }
                    label="Disable video autoplay"
                  />
                  <span className="text-ink">Disable video autoplay</span>
                </div>
              </div>

              <Button variant="primary" onClick={() => void saveDefaults()}>
                Save defaults
              </Button>
            </div>
          ) : null}

          {settingsTab === "updates" ? <UpdatesPanel /> : null}
          {settingsTab === "api" ? <ApiPanel /> : null}
          {settingsTab === "storage" ? <CachePanel /> : null}

          {settingsTab === "about" ? (
            <div className="space-y-3 text-[13px] text-ink-2">
              <h1 className="text-[20px] font-normal text-ink">About</h1>
              <p>Numera Browser v{engineVersion}</p>
              <p>
                Local-first browser profile manager built with Next.js, TypeScript, Tailwind CSS,
                Tauri, and a pure-Rust engine.
              </p>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
}
