"use client";

import { useState } from "react";
import { Button, Dialog } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";

function ColumnModalBody({ initial, onClose }: { initial: Array<string>; onClose: () => void }) {
  const { metadata, setColumns } = useApp();
  const [draft, setDraft] = useState<Set<string>>(() => new Set(initial));

  const toggle = (id: string) => {
    setDraft((prev) => {
      const n = new Set(prev);
      if (n.has(id)) {
        n.delete(id);
      } else {
        n.add(id);
      }
      return n;
    });
  };

  return (
    <>
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-5">
        {metadata.columnGroups.map((group) => (
          <div key={group.group} className="space-y-2">
            <h3 className="text-[12px] font-medium uppercase tracking-wider text-ink-muted">
              {group.group}
            </h3>
            <div className="space-y-1.5">
              {group.columns.map((col) => (
                <label
                  key={col.id}
                  className="flex items-center gap-2 text-[13px] text-ink-row cursor-pointer hover:text-ink"
                >
                  <input
                    type="checkbox"
                    checked={draft.has(col.id)}
                    onChange={() => toggle(col.id)}
                    className="h-3.5 w-3.5 accent-[var(--gl-cta)] rounded-[3px]"
                  />
                  <span>{col.label}</span>
                </label>
              ))}
            </div>
          </div>
        ))}
      </div>
      <div className="mt-6 flex items-center justify-end gap-2 pt-3 border-t border-line-subtle">
        <Button variant="outline" onClick={onClose}>
          Cancel
        </Button>
        <Button
          variant="primary"
          onClick={() => {
            setColumns(Array.from(draft));
            onClose();
          }}
        >
          Save columns
        </Button>
      </div>
    </>
  );
}

export function ColumnModal() {
  const { columnModalOpen, setColumnModalOpen, columns } = useApp();
  return (
    <Dialog
      open={columnModalOpen}
      onOpenChange={setColumnModalOpen}
      title="Customize table columns"
      description="Choose which optional columns appear in the profile list."
      widthClass="max-w-[540px]"
    >
      {columnModalOpen ? (
        <ColumnModalBody
          key={columns.join(",")}
          initial={columns}
          onClose={() => setColumnModalOpen(false)}
        />
      ) : null}
    </Dialog>
  );
}
