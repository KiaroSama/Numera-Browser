"use client";

import { useState } from "react";
import type { MouseEvent } from "react";
import { ChevronRight, Copy, Minus, Moon, PanelLeft, Search, Square, Sun, X } from "lucide-react";
import { windowAction } from "@/api/client";
import type { ViewId } from "@/core/types";
import { useApp } from "@/lib/store";

const VIEW_LABELS: Record<ViewId, string> = {
  profiles: "All profiles",
  proxies: "Proxies",
  extensions: "Extensions",
  engines: "Engines & Scrapling",
  automation: "Automation",
  workflows: "Workflows",
  folders: "Folders",
  health: "Health",
  settings: "Settings",
  help: "Help & Donate",
};

function onHeaderMouseDown(event: MouseEvent<HTMLElement>) {
  if (event.button !== 0) {
    return;
  }
  const target = event.target as HTMLElement;
  if (target.closest("button, a, input, select")) {
    return;
  }
  void windowAction("start-dragging");
}

/**
 * Frameless 38px GoLogin-style top bar. Drag/double-click call the Tauri
 * `/window` bridge, and close stretches flush to the extreme top-right corner.
 */
export function Titlebar() {
  const {
    view,
    activeFolder,
    editorDraft,
    resolvedTheme,
    toggleTheme,
    toggleSidebar,
    setCommandOpen,
  } = useApp();
  const [maximized, setMaximized] = useState(true);

  const crumb = editorDraft
    ? editorDraft._new
      ? "New Browser Profile"
      : editorDraft.name || "Edit Profile"
    : view === "profiles"
      ? (activeFolder ?? "All profiles")
      : VIEW_LABELS[view];

  const onToggleMaximize = () => {
    void windowAction("toggle-maximize").then((res) => {
      if (res && typeof res.maximized === "boolean") {
        setMaximized(res.maximized);
      } else {
        setMaximized((prev) => !prev);
      }
    });
  };

  const onHeaderDoubleClick = (event: MouseEvent<HTMLElement>) => {
    const target = event.target as HTMLElement;
    if (target.closest("button, a, input, select")) {
      return;
    }
    onToggleMaximize();
  };

  return (
    <header
      data-tauri-drag-region
      onMouseDown={onHeaderMouseDown}
      onDoubleClick={onHeaderDoubleClick}
      className="h-[38px] shrink-0 w-full flex items-center justify-between bg-chrome border-b border-line-subtle select-none pl-2 pr-0"
    >
      <div className="flex items-center gap-1 min-w-[140px]">
        <button
          type="button"
          onClick={toggleSidebar}
          aria-label="Toggle sidebar"
          className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
        >
          <PanelLeft className="h-4 w-4" strokeWidth={1.6} />
        </button>
      </div>

      <div
        data-tauri-drag-region
        className="flex items-center gap-1.5 text-[12px] text-ink-2 min-w-0 truncate"
      >
        <span className="text-ink-2">Numera Browser</span>
        <ChevronRight className="h-3.5 w-3.5 text-ink-muted shrink-0" />
        <span className="text-ink truncate">{crumb}</span>
      </div>

      <div className="flex items-center h-full gap-1">
        <button
          type="button"
          onClick={() => setCommandOpen(true)}
          aria-label="Open command palette"
          className="h-[24px] px-2 mr-1 inline-flex items-center gap-1.5 rounded-[4px] border border-line text-[11px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
        >
          <Search className="h-3 w-3" />
          <span className="hidden sm:inline">Ctrl+K</span>
        </button>

        <button
          type="button"
          onClick={toggleTheme}
          aria-label={resolvedTheme === "dark" ? "Switch to light theme" : "Switch to dark theme"}
          className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
        >
          {resolvedTheme === "dark" ? (
            <Sun className="h-3.5 w-3.5" strokeWidth={1.7} />
          ) : (
            <Moon className="h-3.5 w-3.5" strokeWidth={1.7} />
          )}
        </button>

        <div className="flex items-stretch h-full ml-1">
          <button
            type="button"
            aria-label="Minimize window"
            onClick={() => void windowAction("minimize")}
            className="h-full w-11 inline-flex items-center justify-center text-ink-2 hover:bg-hover hover:text-ink cursor-pointer transition-colors"
          >
            <Minus className="h-3.5 w-3.5" strokeWidth={1.6} />
          </button>
          <button
            type="button"
            aria-label={maximized ? "Restore window" : "Maximize window"}
            onClick={onToggleMaximize}
            className="h-full w-11 inline-flex items-center justify-center text-ink-2 hover:bg-hover hover:text-ink cursor-pointer transition-colors"
          >
            {maximized ? (
              <Copy className="h-3 w-3 rotate-180" strokeWidth={1.6} />
            ) : (
              <Square className="h-3 w-3" strokeWidth={1.6} />
            )}
          </button>
          <button
            type="button"
            aria-label="Close window"
            onClick={() => void windowAction("close")}
            className="h-full w-11 inline-flex items-center justify-center text-ink-2 hover:bg-[#e81123] hover:text-white cursor-pointer transition-colors"
          >
            <X className="h-4 w-4" strokeWidth={1.6} />
          </button>
        </div>
      </div>
    </header>
  );
}
