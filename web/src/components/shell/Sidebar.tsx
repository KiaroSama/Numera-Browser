"use client";

import { useMemo, useState } from "react";
import type { ComponentType } from "react";
import {
  Activity,
  ChevronDown,
  CopyPlus,
  Cpu,
  Download,
  Folder,
  Globe,
  HelpCircle,
  KeyRound,
  Layers,
  Plus,
  Puzzle,
  Settings,
  SlidersHorizontal,
  Workflow,
  Zap,
} from "lucide-react";
import { DropdownMenu, Hint } from "@/components/ui/primitives";
import type { ViewId } from "@/core/types";
import { useApp } from "@/lib/store";
import { cn } from "@/lib/utils";

const PRIMARY_NAV: Array<{
  id: ViewId;
  label: string;
  icon: ComponentType<{ className?: string }>;
}> = [
  { id: "profiles", label: "All profiles", icon: Layers },
  { id: "proxies", label: "Proxies", icon: Globe },
  { id: "extensions", label: "Extensions", icon: Puzzle },
  { id: "engines", label: "Engines & Scrapling", icon: Cpu },
  { id: "automation", label: "Automation", icon: Zap },
  { id: "workflows", label: "Workflows", icon: Workflow },
];

export function Sidebar() {
  const {
    view,
    setView,
    setSettingsTab,
    sidebarCollapsed,
    config,
    profiles,
    activeFolder,
    setActiveFolder,
    openNewProfile,
    createMultipleProfiles,
    setImportModalOpen,
    ready,
    authRequired,
    startupError,
    engineOnline,
    engineVersion,
  } = useApp();

  const [bulkCount, setBulkCount] = useState(5);
  const [splitOpen, setSplitOpen] = useState(false);

  const folders = useMemo(() => {
    const list = new Set<string>(config.folders ?? []);
    for (const p of profiles) {
      if (p.folder) {
        list.add(p.folder);
      }
    }
    return Array.from(list);
  }, [config.folders, profiles]);

  const countForFolder = (folder: string) => profiles.filter((p) => p.folder === folder).length;

  return (
    <aside
      aria-label="Primary navigation"
      className={cn(
        "shrink-0 h-full bg-rail border-r border-line-subtle flex flex-col transition-[width] duration-150",
        sidebarCollapsed ? "w-[60px]" : "w-[246px]",
      )}
    >
      {/* Workspace Brand Row */}
      <div
        className={cn(
          "h-[52px] shrink-0 flex items-center gap-2.5 px-3.5",
          sidebarCollapsed && "justify-center px-0",
        )}
      >
        <img
          src="/logo-512.png"
          alt="Numera Browser logo"
          className="h-6 w-6 rounded-[5px] shrink-0"
        />
        {!sidebarCollapsed ? (
          <span className="text-[14px] font-medium text-ink truncate">Numera Browser</span>
        ) : null}
      </div>

      {/* GoLogin-exact Add profile split button (h=40px) */}
      <div className={cn("shrink-0 px-3 pb-3", sidebarCollapsed && "px-2")}>
        {sidebarCollapsed ? (
          <Hint label="Add profile">
            <button
              type="button"
              onClick={openNewProfile}
              aria-label="Add profile"
              className="h-[40px] w-full rounded-[4px] bg-accent hover:bg-accent-hover text-white inline-flex items-center justify-center cursor-pointer"
            >
              <Plus className="h-4 w-4" />
            </button>
          </Hint>
        ) : (
          <div className="flex shrink-0 h-[40px] w-full rounded-[4px] overflow-hidden bg-accent">
            <button
              type="button"
              onClick={openNewProfile}
              className="flex-1 h-[40px] px-3 py-2 bg-accent text-[14px] font-normal leading-6 text-white hover:bg-accent-hover transition-colors cursor-pointer"
            >
              Add profile
            </button>
            <DropdownMenu.Root open={splitOpen} onOpenChange={setSplitOpen}>
              <DropdownMenu.Trigger asChild>
                <button
                  type="button"
                  aria-label="More profile creation options"
                  className="w-8 h-full inline-flex items-center justify-center border-l border-white/20 text-white hover:bg-accent-hover transition-colors cursor-pointer"
                >
                  <ChevronDown className="h-3.5 w-3.5" />
                </button>
              </DropdownMenu.Trigger>
              <DropdownMenu.Portal>
                <DropdownMenu.Content
                  align="end"
                  sideOffset={6}
                  className="z-[80] w-[224px] rounded-[6px] border border-line bg-card p-1.5 shadow-[var(--menu-shadow)] text-ink"
                >
                  {/* Item 1: Add multiple profiles [5] inline count */}
                  <div className="flex items-center justify-between gap-2 rounded-[4px] px-2.5 py-2 hover:bg-hover">
                    <button
                      type="button"
                      onClick={() => {
                        setSplitOpen(false);
                        void createMultipleProfiles(bulkCount);
                      }}
                      className="flex items-center gap-2 text-[13px] text-ink cursor-pointer flex-1 text-left"
                    >
                      <CopyPlus className="h-3.5 w-3.5 text-ink-2 shrink-0" />
                      <span>Add multiple profiles</span>
                    </button>
                    <input
                      type="number"
                      min={1}
                      max={50}
                      value={bulkCount}
                      aria-label="Number of profiles to create"
                      onClick={(e) => e.stopPropagation()}
                      onChange={(e) => setBulkCount(Number(e.target.value) || 1)}
                      className="w-[44px] h-[24px] rounded-[3px] border border-control bg-panel text-center text-[12px] text-ink tabular-nums"
                    />
                  </div>
                  <DropdownMenu.Item
                    onSelect={() => {
                      setSettingsTab("default-profile");
                      setView("settings");
                    }}
                    className="flex items-center gap-2 rounded-[4px] px-2.5 py-2 text-[13px] text-ink hover:bg-hover outline-none cursor-pointer"
                  >
                    <SlidersHorizontal className="h-3.5 w-3.5 text-ink-2 shrink-0" />
                    <span className="truncate">Edit default profile settings</span>
                  </DropdownMenu.Item>
                  <DropdownMenu.Item
                    onSelect={() => setImportModalOpen(true)}
                    className="flex items-center gap-2 rounded-[4px] px-2.5 py-2 text-[13px] text-ink hover:bg-hover outline-none cursor-pointer"
                  >
                    <Download className="h-3.5 w-3.5 text-ink-2 shrink-0" />
                    <span>Import profiles</span>
                  </DropdownMenu.Item>
                </DropdownMenu.Content>
              </DropdownMenu.Portal>
            </DropdownMenu.Root>
          </div>
        )}
      </div>

      {/* Main Nav */}
      <nav className="flex-1 overflow-y-auto px-2 space-y-0.5">
        {PRIMARY_NAV.map((item) => {
          const Icon = item.icon;
          const active =
            view === item.id && (item.id !== "profiles" || activeFolder === "All profiles");
          const btn = (
            <button
              key={item.id}
              type="button"
              data-action="nav"
              data-id={item.id}
              onClick={() => {
                if (item.id === "profiles") {
                  setActiveFolder("All profiles");
                }
                setView(item.id);
              }}
              className={cn(
                "ps-navitem w-full h-[36px] rounded-[4px] flex items-center gap-2.5 px-2.5 text-[14px] leading-[24px] font-normal transition-colors cursor-pointer",
                sidebarCollapsed && "justify-center px-0",
                active
                  ? "active bg-hover text-[var(--tx-nav)]"
                  : "text-ink-2 hover:bg-hover/70 hover:text-[var(--tx-nav)]",
              )}
            >
              <Icon className="h-4 w-4 shrink-0" />
              {!sidebarCollapsed ? <span className="truncate">{item.label}</span> : null}
            </button>
          );
          return sidebarCollapsed ? (
            <Hint key={item.id} label={item.label}>
              {btn}
            </Hint>
          ) : (
            btn
          );
        })}

        {/* Quick API & MCP shortcut matching GoLogin placement */}
        {!sidebarCollapsed ? (
          <button
            type="button"
            onClick={() => {
              setSettingsTab("api");
              setView("settings");
            }}
            className="w-full h-[34px] rounded-[4px] flex items-center gap-2.5 px-2.5 text-[14px] font-normal text-ink-2 hover:bg-hover/70 hover:text-ink transition-colors cursor-pointer"
          >
            <KeyRound className="h-4 w-4 shrink-0" />
            <span className="truncate">API &amp; MCP</span>
          </button>
        ) : null}

        {/* Folders section */}
        {!sidebarCollapsed ? (
          <div className="pt-4 pb-1">
            <div className="flex items-center justify-between px-2.5 pb-1.5">
              <span className="text-[11px] font-medium uppercase tracking-wider text-ink-muted">
                Folders
              </span>
              <button
                type="button"
                onClick={() => setView("folders")}
                className="text-[11px] text-accent-text hover:underline cursor-pointer"
              >
                Manage
              </button>
            </div>
            <button
              type="button"
              onClick={() => {
                setActiveFolder("All profiles");
                setView("profiles");
              }}
              className={cn(
                "w-full h-[32px] rounded-[4px] flex items-center justify-between px-2.5 text-[13px] cursor-pointer",
                view === "profiles" && activeFolder === "All profiles"
                  ? "bg-hover text-ink"
                  : "text-ink-2 hover:bg-hover/70 hover:text-ink",
              )}
            >
              <span className="flex items-center gap-2 truncate">
                <Folder className="h-3.5 w-3.5 shrink-0" />
                <span className="truncate">All profiles</span>
              </span>
              <span className="text-[12px] text-ink-muted tabular-nums">{profiles.length}</span>
            </button>
            {folders.map((folder) => (
              <button
                key={folder}
                type="button"
                onClick={() => {
                  setActiveFolder(folder);
                  setView("profiles");
                }}
                className={cn(
                  "w-full h-[32px] rounded-[4px] flex items-center justify-between px-2.5 text-[13px] cursor-pointer",
                  view === "profiles" && activeFolder === folder
                    ? "bg-hover text-ink"
                    : "text-ink-2 hover:bg-hover/70 hover:text-ink",
                )}
              >
                <span className="flex items-center gap-2 truncate">
                  <Folder className="h-3.5 w-3.5 shrink-0" />
                  <span className="truncate">{folder}</span>
                </span>
                <span className="text-[12px] text-ink-muted tabular-nums">
                  {countForFolder(folder)}
                </span>
              </button>
            ))}
          </div>
        ) : null}
      </nav>

      {/* Bottom Utility Links + Engine Status */}
      <div className="shrink-0 border-t border-line-subtle px-2 py-2 space-y-0.5">
        {(
          [
            { id: "health" as ViewId, label: "Health", icon: Activity },
            { id: "settings" as ViewId, label: "Settings", icon: Settings },
            { id: "help" as ViewId, label: "Help & Donate", icon: HelpCircle },
          ] as const
        ).map((item) => {
          const Icon = item.icon;
          const active = view === item.id;
          return (
            <button
              key={item.id}
              type="button"
              data-action="nav"
              data-id={item.id}
              onClick={() => setView(item.id)}
              className={cn(
                "ps-navitem w-full h-[32px] rounded-[4px] flex items-center gap-2.5 px-2.5 text-[13px] transition-colors cursor-pointer",
                sidebarCollapsed && "justify-center px-0",
                active ? "active bg-hover text-ink" : "text-ink-2 hover:bg-hover/70 hover:text-ink",
              )}
            >
              <Icon className="h-4 w-4 shrink-0" />
              {!sidebarCollapsed ? <span className="truncate">{item.label}</span> : null}
            </button>
          );
        })}

        <div
          className={cn(
            "ps-side-foot flex items-center justify-between px-2.5 pt-2 pb-1 text-[11px] text-ink-muted",
            ready && engineOnline && !authRequired && !startupError && "live",
            sidebarCollapsed && "justify-center px-0",
          )}
        >
          <span className="flex items-center gap-1.5">
            <span className={cn("h-2 w-2 rounded-full", engineOnline ? "bg-ok" : "bg-danger")} />
            {!sidebarCollapsed ? <span>{engineOnline ? "Engine online" : "Offline"}</span> : null}
          </span>
          {!sidebarCollapsed ? <span className="tabular-nums">v{engineVersion}</span> : null}
        </div>
      </div>
    </aside>
  );
}
