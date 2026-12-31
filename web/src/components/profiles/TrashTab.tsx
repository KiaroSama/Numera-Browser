"use client";

import { RotateCcw, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { formatRelativeTime, errorMessage } from "@/lib/utils";

export function TrashTab() {
  const { trash, refreshTrash, refreshProfiles, notify, askConfirm } = useApp();

  const onRestore = async (id: string) => {
    try {
      await api.restoreTrash(id);
      await Promise.all([refreshTrash(), refreshProfiles()]);
      notify("Profile restored.");
    } catch (error) {
      notify(errorMessage(error, "Could not restore profile."), true);
    }
  };

  const onPurge = (id: string, name: string) => {
    askConfirm({
      title: `Permanently delete "${name}"?`,
      description: "This removes the profile and its local session files permanently.",
      confirmLabel: "Delete permanently",
      danger: true,
      onConfirm: async () => {
        try {
          await api.purgeTrash(id);
          await refreshTrash();
          notify("Profile permanently deleted.");
        } catch (error) {
          notify(errorMessage(error, "Could not delete profile."), true);
        }
      },
    });
  };

  const onEmpty = () => {
    askConfirm({
      title: `Empty Trash (${trash.length})?`,
      description: "All trashed profiles will be permanently removed.",
      confirmLabel: "Empty Trash",
      danger: true,
      onConfirm: async () => {
        try {
          await api.emptyTrash();
          await refreshTrash();
          notify("Trash emptied.");
        } catch (error) {
          notify(errorMessage(error, "Could not empty Trash."), true);
        }
      },
    });
  };

  return (
    <div className="flex-1 overflow-y-auto px-5 py-4">
      <div className="flex items-center justify-between pb-3 border-b border-line-subtle">
        <p className="text-[13px] text-ink-2">
          Deleted profiles stay here until you restore them or empty Trash.
        </p>
        {trash.length > 0 ? (
          <Button variant="danger" size="sm" onClick={onEmpty}>
            <Trash2 className="h-3.5 w-3.5" />
            Empty Trash
          </Button>
        ) : null}
      </div>

      {trash.length === 0 ? (
        <div className="py-16 text-center text-[13px] text-ink-muted">Trash is empty.</div>
      ) : (
        <div className="divide-y divide-line-subtle">
          {trash.map((item) => (
            <div
              key={item.profile_id}
              className="flex items-center justify-between py-3 px-2 hover:bg-hover/40"
            >
              <div className="min-w-0">
                <div className="text-[14px] text-ink truncate">{item.name}</div>
                <div className="text-[12px] text-ink-muted">
                  Deleted {formatRelativeTime(item.deleted_at)}
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <Button variant="outline" size="sm" onClick={() => void onRestore(item.profile_id)}>
                  <RotateCcw className="h-3.5 w-3.5" />
                  Restore
                </Button>
                <Button
                  variant="danger"
                  size="sm"
                  onClick={() => onPurge(item.profile_id, item.name)}
                >
                  Delete permanently
                </Button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
