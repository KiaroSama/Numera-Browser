"use client";

import {
  Copy,
  Download,
  FolderInput,
  Globe,
  Pin,
  PinOff,
  Play,
  SlidersHorizontal,
  Square,
  Trash2,
  MoreHorizontal,
} from "lucide-react";
import { DropdownMenu } from "@/components/ui/primitives";
import type { ProfileRecord } from "@/core/types";
import { profileSessionAction } from "@/lib/profile-session";

export function ProfileRowMenu({
  profile,
  onRun,
  onStop,
  onOpenDrawer,
  onEdit,
  onClone,
  onTogglePin,
  onExportCookies,
  onMoveFolder,
  onDelete,
  folders,
}: {
  profile: ProfileRecord;
  onRun: () => void;
  onStop: () => void;
  onOpenDrawer: () => void;
  onEdit: () => void;
  onClone: () => void;
  onTogglePin: () => void;
  onExportCookies: () => void;
  onMoveFolder: (folder: string) => void;
  onDelete: () => void;
  folders: Array<string>;
}) {
  const session = profileSessionAction(profile.status);
  return (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger asChild>
        <button
          type="button"
          aria-label={`More actions for ${profile.name}`}
          onClick={(e) => e.stopPropagation()}
          className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
        >
          <MoreHorizontal className="h-4 w-4" />
        </button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={4}
          onClick={(e) => e.stopPropagation()}
          className="z-[80] min-w-[196px] rounded-[6px] border border-line bg-card p-1 shadow-[var(--menu-shadow)] text-[13px] text-ink"
        >
          <DropdownMenu.Item
            disabled={session.action === null}
            onSelect={
              session.action === "stop" ? onStop : session.action === "run" ? onRun : undefined
            }
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer data-[disabled]:cursor-not-allowed data-[disabled]:text-ink-muted"
          >
            {session.action === "stop" ? (
              <Square className="h-3.5 w-3.5 text-danger" />
            ) : session.action === "run" ? (
              <Play className="h-3.5 w-3.5 text-ok" />
            ) : null}
            {session.menuLabel}
          </DropdownMenu.Item>
          <DropdownMenu.Item
            onSelect={onOpenDrawer}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
          >
            <SlidersHorizontal className="h-3.5 w-3.5 text-ink-2" />
            Settings
          </DropdownMenu.Item>
          <DropdownMenu.Item
            onSelect={onEdit}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
          >
            <Globe className="h-3.5 w-3.5 text-ink-2" />
            Edit full profile
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="my-1 h-px bg-line-subtle" />

          <DropdownMenu.Item
            onSelect={onClone}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
          >
            <Copy className="h-3.5 w-3.5 text-ink-2" />
            Clone
          </DropdownMenu.Item>
          <DropdownMenu.Item
            onSelect={onTogglePin}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
          >
            {profile.pinned ? (
              <PinOff className="h-3.5 w-3.5 text-ink-2" />
            ) : (
              <Pin className="h-3.5 w-3.5 text-ink-2" />
            )}
            {profile.pinned ? "Unpin profile" : "Pin profile"}
          </DropdownMenu.Item>
          <DropdownMenu.Item
            onSelect={onExportCookies}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
          >
            <Download className="h-3.5 w-3.5 text-ink-2" />
            Export cookies
          </DropdownMenu.Item>

          {folders.length > 0 ? (
            <DropdownMenu.Sub>
              <DropdownMenu.SubTrigger className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer">
                <FolderInput className="h-3.5 w-3.5 text-ink-2" />
                Move to folder
              </DropdownMenu.SubTrigger>
              <DropdownMenu.Portal>
                <DropdownMenu.SubContent className="z-[85] min-w-[160px] rounded-[6px] border border-line bg-card p-1 shadow-[var(--menu-shadow)] text-[13px] text-ink">
                  {folders.map((folder) => (
                    <DropdownMenu.Item
                      key={folder}
                      onSelect={() => onMoveFolder(folder)}
                      className="rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
                    >
                      {folder}
                    </DropdownMenu.Item>
                  ))}
                </DropdownMenu.SubContent>
              </DropdownMenu.Portal>
            </DropdownMenu.Sub>
          ) : null}

          <DropdownMenu.Separator className="my-1 h-px bg-line-subtle" />

          <DropdownMenu.Item
            onSelect={onDelete}
            className="flex items-center gap-2 rounded-[4px] px-2.5 py-1.5 text-danger hover:bg-danger/10 outline-none cursor-pointer"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Move to Trash
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
