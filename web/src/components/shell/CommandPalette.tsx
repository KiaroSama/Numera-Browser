"use client";

import { useMemo, useState } from "react";
import { Search } from "lucide-react";
import { Dialog, Input } from "@/components/ui/primitives";
import type { ViewId } from "@/core/types";
import { useApp } from "@/lib/store";

interface CmdItem {
  id: string;
  label: string;
  group: string;
  run: () => void;
}

export function CommandPalette() {
  const {
    commandOpen,
    setCommandOpen,
    setView,
    setSettingsTab,
    openNewProfile,
    toggleTheme,
    profiles,
    setDrawerProfileId,
    launchProfile,
  } = useApp();
  const [query, setQuery] = useState("");

  const items = useMemo<Array<CmdItem>>(() => {
    const go = (v: ViewId) => () => {
      setView(v);
      setCommandOpen(false);
    };
    const base: Array<CmdItem> = [
      {
        id: "new-profile",
        label: "Create new browser profile",
        group: "Actions",
        run: () => {
          setCommandOpen(false);
          openNewProfile();
        },
      },
      {
        id: "toggle-theme",
        label: "Toggle light / dark theme",
        group: "Actions",
        run: () => {
          toggleTheme();
          setCommandOpen(false);
        },
      },
      {
        id: "open-storage",
        label: "Open storage & cache cleaner",
        group: "Settings",
        run: () => {
          setSettingsTab("storage");
          setView("settings");
          setCommandOpen(false);
        },
      },
      {
        id: "open-api",
        label: "Open API & access tokens",
        group: "Settings",
        run: () => {
          setSettingsTab("api");
          setView("settings");
          setCommandOpen(false);
        },
      },
      { id: "v-profiles", label: "Go to All profiles", group: "Views", run: go("profiles") },
      { id: "v-proxies", label: "Go to Proxies", group: "Views", run: go("proxies") },
      { id: "v-ext", label: "Go to Extensions", group: "Views", run: go("extensions") },
      { id: "v-eng", label: "Go to Engines & Scrapling", group: "Views", run: go("engines") },
      { id: "v-auto", label: "Go to Automation", group: "Views", run: go("automation") },
      { id: "v-wf", label: "Go to Workflows", group: "Views", run: go("workflows") },
      { id: "v-folders", label: "Go to Folders", group: "Views", run: go("folders") },
      { id: "v-health", label: "Go to Health", group: "Views", run: go("health") },
      { id: "v-settings", label: "Go to Settings", group: "Views", run: go("settings") },
      { id: "v-help", label: "Go to Help & Donate", group: "Views", run: go("help") },
    ];
    for (const p of profiles.slice(0, 40)) {
      base.push(
        {
          id: `p-open-${p.id}`,
          label: `Inspect profile: ${p.name}`,
          group: "Profiles",
          run: () => {
            setView("profiles");
            setDrawerProfileId(p.id);
            setCommandOpen(false);
          },
        },
        {
          id: `p-run-${p.id}`,
          label: `Run profile: ${p.name}`,
          group: "Profiles",
          run: () => {
            setCommandOpen(false);
            void launchProfile(p.id);
          },
        },
      );
    }
    return base;
  }, [
    launchProfile,
    openNewProfile,
    profiles,
    setCommandOpen,
    setDrawerProfileId,
    setSettingsTab,
    setView,
    toggleTheme,
  ]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return items.slice(0, 18);
    }
    return items.filter(
      (i) => i.label.toLowerCase().includes(q) || i.group.toLowerCase().includes(q),
    );
  }, [items, query]);

  return (
    <Dialog
      open={commandOpen}
      onOpenChange={(open) => {
        if (!open) {
          setQuery("");
        }
        setCommandOpen(open);
      }}
      title="Command Palette"
      description="Jump to views, settings, actions, or profiles."
      widthClass="max-w-[540px]"
    >
      <div className="relative">
        <Search className="absolute left-3 top-2.5 h-4 w-4 text-ink-muted" />
        <Input
          autoFocus
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search commands or profiles..."
          className="pl-9"
        />
      </div>
      <div className="mt-3 max-h-[340px] overflow-y-auto space-y-1">
        {filtered.length === 0 ? (
          <div className="py-8 text-center text-[13px] text-ink-muted">No matching commands.</div>
        ) : (
          filtered.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={item.run}
              className="w-full flex items-center justify-between rounded-[4px] px-3 py-2 text-[13px] text-ink-row hover:bg-hover hover:text-ink cursor-pointer text-left"
            >
              <span className="truncate">{item.label}</span>
              <span className="text-[11px] text-ink-muted ml-3 shrink-0">{item.group}</span>
            </button>
          ))
        )}
      </div>
    </Dialog>
  );
}
