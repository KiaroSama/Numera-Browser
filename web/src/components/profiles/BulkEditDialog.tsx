"use client";

import { Button, Dialog, Input, Select } from "@/components/ui/primitives";
import type { ProxyRecord } from "@/core/types";

export type BulkModalMode =
  | null
  | "folder"
  | "tags"
  | "extensions"
  | "bookmarks"
  | "rename"
  | "proxy";

export function BulkEditDialog({
  mode,
  value,
  selectedCount,
  folders,
  proxies,
  onChangeValue,
  onClose,
  onApply,
}: {
  mode: BulkModalMode;
  value: string;
  selectedCount: number;
  folders: Array<string>;
  proxies: Array<ProxyRecord>;
  onChangeValue: (val: string) => void;
  onClose: () => void;
  onApply: () => void;
}) {
  const title =
    mode === "folder"
      ? "Move selected profiles to folder"
      : mode === "proxy"
        ? "Assign proxy to selected profiles"
        : mode === "tags"
          ? "Edit tags"
          : mode === "extensions"
            ? "Set extensions"
            : mode === "bookmarks"
              ? "Set bookmarks"
              : "Rename selected profiles";

  return (
    <Dialog
      open={mode !== null}
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      title={title}
    >
      <div className="space-y-4">
        {mode === "folder" ? (
          <Select value={value} onChange={(e) => onChangeValue(e.target.value)}>
            {folders.map((f) => (
              <option key={f} value={f}>
                {f}
              </option>
            ))}
          </Select>
        ) : mode === "proxy" ? (
          <Select value={value} onChange={(e) => onChangeValue(e.target.value)}>
            <option value="">No proxy</option>
            {proxies.map((pr) => (
              <option key={pr.id ?? pr.host} value={pr.id ?? ""}>
                {pr.label || `${pr.host}:${pr.port}`}
              </option>
            ))}
          </Select>
        ) : (
          <Input
            value={value}
            onChange={(e) => onChangeValue(e.target.value)}
            placeholder={
              mode === "tags"
                ? "client-a, priority"
                : mode === "rename"
                  ? "New profile name"
                  : "One entry per line"
            }
          />
        )}
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" onClick={onApply}>
            Apply to {selectedCount}
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
