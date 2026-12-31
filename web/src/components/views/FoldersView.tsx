"use client";

import { useState } from "react";
import { Folder, Pencil, Plus, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button, Dialog, Input } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

export function FoldersView() {
  const { config, profiles, refreshAll, notify, askConfirm } = useApp();
  const [name, setName] = useState("");
  const [renameFrom, setRenameFrom] = useState<string | null>(null);
  const [renameTo, setRenameTo] = useState("");

  const folders = config.folders ?? [];

  const create = async () => {
    const clean = name.trim();
    if (!clean) {
      return;
    }
    try {
      await api.createFolder(clean);
      setName("");
      await refreshAll();
      notify(`Created folder "${clean}".`);
    } catch (error) {
      notify(errorMessage(error, "Could not create folder."), true);
    }
  };

  const commitRename = async () => {
    if (!renameFrom || !renameTo.trim()) {
      return;
    }
    try {
      await api.renameFolder(renameFrom, renameTo.trim());
      setRenameFrom(null);
      await refreshAll();
      notify("Folder renamed.");
    } catch (error) {
      notify(errorMessage(error, "Could not rename folder."), true);
    }
  };

  const remove = (target: string) => {
    askConfirm({
      title: `Delete folder "${target}"?`,
      description: "Profiles inside it move to Unfiled. Their sessions remain intact.",
      confirmLabel: "Delete folder",
      danger: true,
      onConfirm: async () => {
        try {
          await api.deleteFolder(target);
          await refreshAll();
          notify(`Deleted folder "${target}".`);
        } catch (error) {
          notify(errorMessage(error, "Could not delete folder."), true);
        }
      },
    });
  };

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[680px] space-y-6">
        <div>
          <h1 className="text-[20px] font-normal text-ink">Folders</h1>
          <p className="mt-1 text-[13px] text-ink-2">Organize profiles into local folders.</p>
        </div>

        <div className="flex gap-2">
          <Input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="New folder name"
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                void create();
              }
            }}
          />
          <Button variant="primary" disabled={!name.trim()} onClick={() => void create()}>
            <Plus className="h-4 w-4" />
            Create folder
          </Button>
        </div>

        <div className="divide-y divide-line-subtle border-t border-line-subtle">
          {folders.length === 0 ? (
            <p className="py-10 text-center text-[13px] text-ink-muted">No folders created yet.</p>
          ) : (
            folders.map((folder) => {
              const count = profiles.filter((p) => p.folder === folder).length;
              return (
                <div key={folder} className="flex items-center justify-between py-3">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <Folder className="h-4 w-4 text-ink-2 shrink-0" />
                    <span className="text-[14px] text-ink truncate">{folder}</span>
                    <span className="text-[12px] text-ink-muted tabular-nums">({count})</span>
                  </div>
                  <div className="flex items-center gap-1.5">
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => {
                        setRenameFrom(folder);
                        setRenameTo(folder);
                      }}
                    >
                      <Pencil className="h-3.5 w-3.5" />
                      Rename
                    </Button>
                    <Button variant="ghost" size="sm" onClick={() => remove(folder)}>
                      <Trash2 className="h-3.5 w-3.5 text-danger" />
                      Delete
                    </Button>
                  </div>
                </div>
              );
            })
          )}
        </div>
      </div>

      <Dialog
        open={renameFrom !== null}
        onOpenChange={(open) => {
          if (!open) {
            setRenameFrom(null);
          }
        }}
        title="Rename folder"
      >
        <div className="space-y-4">
          <Input
            value={renameTo}
            onChange={(e) => setRenameTo(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                void commitRename();
              }
            }}
          />
          <div className="flex justify-end gap-2">
            <Button variant="outline" onClick={() => setRenameFrom(null)}>
              Cancel
            </Button>
            <Button variant="primary" onClick={() => void commitRename()}>
              Save name
            </Button>
          </div>
        </div>
      </Dialog>
    </div>
  );
}
