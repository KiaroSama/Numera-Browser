"use client";

import {
  Bookmark,
  Copy,
  Download,
  FolderPlus,
  Globe,
  Pencil,
  Play,
  Puzzle,
  RefreshCw,
  Square,
  Tag,
  Trash2,
  X,
} from "lucide-react";
import type { ComponentType } from "react";
import { cn } from "@/lib/utils";

function BulkBtn({
  label,
  icon: Icon,
  onClick,
  danger = false,
}: {
  label: string;
  icon: ComponentType<{ className?: string }>;
  onClick: () => void;
  danger?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "inline-flex items-center gap-1.5 h-[28px] px-2.5 rounded-[4px] text-[12px] font-normal whitespace-nowrap transition-colors cursor-pointer",
        danger ? "text-danger hover:bg-danger/10" : "text-ink-2 hover:bg-hover hover:text-ink",
      )}
    >
      <Icon className="h-3.5 w-3.5 shrink-0" />
      <span>{label}</span>
    </button>
  );
}

/** GoLogin-matched 2-row flat bulk action bar rendered when >= 1 profile is selected. */
export function BulkBar({
  count,
  onClear,
  onRun,
  onStop,
  onFolder,
  onProxy,
  onTags,
  onExtensions,
  onBookmarks,
  onRename,
  onClone,
  onExport,
  onUpdateFingerprint,
  onDelete,
}: {
  count: number;
  onClear: () => void;
  onRun: () => void;
  onStop: () => void;
  onFolder: () => void;
  onProxy: () => void;
  onTags: () => void;
  onExtensions: () => void;
  onBookmarks: () => void;
  onRename: () => void;
  onClone: () => void;
  onExport: () => void;
  onUpdateFingerprint: () => void;
  onDelete: () => void;
}) {
  if (count === 0) {
    return null;
  }

  return (
    <div
      role="region"
      aria-label="Bulk profile actions"
      className="border-b border-line-subtle bg-panel px-4 py-2 space-y-1"
    >
      <div className="flex flex-wrap items-center gap-1">
        <button
          type="button"
          onClick={onClear}
          className="inline-flex items-center gap-1.5 h-[28px] px-2.5 mr-1 rounded-[4px] border border-accent-text/40 bg-accent-dim text-[12px] text-accent-text cursor-pointer"
        >
          <span className="tabular-nums">Selected {count}</span>
          <X className="h-3 w-3" />
        </button>
        <BulkBtn label="Run profile" icon={Play} onClick={onRun} />
        <BulkBtn label="Stop profile" icon={Square} onClick={onStop} />
        <BulkBtn label="Add to folder" icon={FolderPlus} onClick={onFolder} />
        <BulkBtn label="Proxy" icon={Globe} onClick={onProxy} />
        <BulkBtn label="Edit tags" icon={Tag} onClick={onTags} />
        <BulkBtn label="Edit extensions" icon={Puzzle} onClick={onExtensions} />
        <BulkBtn label="Edit bookmarks" icon={Bookmark} onClick={onBookmarks} />
        <BulkBtn label="Rename profile" icon={Pencil} onClick={onRename} />
        <BulkBtn label="Clone" icon={Copy} onClick={onClone} />
      </div>
      <div className="flex flex-wrap items-center gap-1">
        <BulkBtn label="Export profiles" icon={Download} onClick={onExport} />
        <BulkBtn label="Update fingerprint" icon={RefreshCw} onClick={onUpdateFingerprint} />
        <BulkBtn label="Delete" icon={Trash2} onClick={onDelete} danger />
      </div>
    </div>
  );
}
