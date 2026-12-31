"use client";

import { useMemo, useState } from "react";
import { api } from "@/api/endpoints";
import { Button, Dialog, Input, Textarea } from "@/components/ui/primitives";
import type { JsonValue } from "@/core/api-types";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

function LanguagesPickerBody({
  selected,
  onSave,
  onClose,
}: {
  selected: Array<string>;
  onSave: (codes: Array<string>) => void;
  onClose: () => void;
}) {
  const { catalogs, metadata } = useApp();
  const [query, setQuery] = useState("");
  const [draft, setDraft] = useState<Set<string>>(() => new Set(selected));
  const langCatalog = catalogs?.languages;

  const list = useMemo(() => {
    const src =
      langCatalog && langCatalog.length > 0
        ? langCatalog
        : metadata.locales.map((l) => ({ code: l.code, label: l.code }));
    const q = query.trim().toLowerCase();
    return q
      ? src.filter((l) => l.code.toLowerCase().includes(q) || l.label.toLowerCase().includes(q))
      : src;
  }, [langCatalog, metadata.locales, query]);

  const toggle = (code: string) => {
    setDraft((prev) => {
      const next = new Set(prev);
      if (next.has(code)) {
        next.delete(code);
      } else {
        next.add(code);
      }
      return next;
    });
  };

  return (
    <>
      <Input
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder="Search languages..."
      />
      <div className="mt-3 max-h-[340px] overflow-y-auto rounded-[4px] border border-line divide-y divide-line-subtle">
        {list.slice(0, 250).map((item) => (
          <label
            key={item.code}
            className="flex items-center justify-between px-3 py-2 text-[13px] text-ink-row hover:bg-hover cursor-pointer"
          >
            <span className="truncate pr-3">
              {item.label} <span className="text-ink-muted text-[11px]">{item.code}</span>
            </span>
            <input
              type="checkbox"
              checked={draft.has(item.code)}
              onChange={() => toggle(item.code)}
              className="h-3.5 w-3.5 accent-[var(--gl-cta)] shrink-0"
            />
          </label>
        ))}
      </div>
      <div className="mt-4 flex items-center justify-between pt-3 border-t border-line-subtle">
        <span className="text-[12px] text-ink-muted tabular-nums">{draft.size} selected</span>
        <div className="flex gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={() => {
              onSave(draft.size > 0 ? Array.from(draft) : ["en-US"]);
              onClose();
            }}
          >
            Save
          </Button>
        </div>
      </div>
    </>
  );
}

export function LanguagesModal({
  open,
  onOpenChange,
  selected,
  onSave,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  selected: Array<string>;
  onSave: (codes: Array<string>) => void;
}) {
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title="Languages"
      description="Select one or more browser languages. The first language is primary."
      widthClass="max-w-[460px]"
    >
      {open ? (
        <LanguagesPickerBody
          key={selected.join(",")}
          selected={selected}
          onSave={onSave}
          onClose={() => onOpenChange(false)}
        />
      ) : null}
    </Dialog>
  );
}

function FontsPickerBody({
  selected,
  onSave,
  onClose,
}: {
  selected: Array<string>;
  onSave: (fonts: Array<string>) => void;
  onClose: () => void;
}) {
  const { catalogs } = useApp();
  const [query, setQuery] = useState("");
  const [draft, setDraft] = useState<Set<string>>(() => new Set(selected));
  const fontCatalog = catalogs?.fonts;

  const list = useMemo(() => {
    const src =
      fontCatalog && fontCatalog.length > 0
        ? fontCatalog
        : [
            "Arial",
            "Calibri",
            "Consolas",
            "Courier New",
            "Georgia",
            "Roboto",
            "Segoe UI",
            "Times New Roman",
            "Verdana",
          ];
    const q = query.trim().toLowerCase();
    return q ? src.filter((f) => f.toLowerCase().includes(q)) : src;
  }, [fontCatalog, query]);

  const toggle = (font: string) => {
    setDraft((prev) => {
      const next = new Set(prev);
      if (next.has(font)) {
        next.delete(font);
      } else {
        next.add(font);
      }
      return next;
    });
  };

  return (
    <>
      <Input
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder="Search fonts..."
      />
      <div className="mt-3 max-h-[360px] overflow-y-auto rounded-[4px] border border-line divide-y divide-line-subtle">
        {list.map((font) => (
          <label
            key={font}
            className="flex items-center justify-between px-3 py-2 text-[13px] text-ink-row hover:bg-hover cursor-pointer"
          >
            <span className="truncate pr-3">{font}</span>
            <input
              type="checkbox"
              checked={draft.has(font)}
              onChange={() => toggle(font)}
              className="h-3.5 w-3.5 accent-[var(--gl-cta)] shrink-0"
            />
          </label>
        ))}
      </div>
      <div className="mt-4 flex items-center justify-between pt-3 border-t border-line-subtle">
        <span className="text-[12px] text-ink-muted tabular-nums">{draft.size} selected</span>
        <div className="flex gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={() => {
              onSave(Array.from(draft));
              onClose();
            }}
          >
            Save
          </Button>
        </div>
      </div>
    </>
  );
}

export function FontsModal({
  open,
  onOpenChange,
  selected,
  onSave,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  selected: Array<string>;
  onSave: (fonts: Array<string>) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange} title="Fonts" widthClass="max-w-[460px]">
      {open ? (
        <FontsPickerBody
          key={selected.join(",")}
          selected={selected}
          onSave={onSave}
          onClose={() => onOpenChange(false)}
        />
      ) : null}
    </Dialog>
  );
}

export function ImportProfilesModal() {
  const { importModalOpen, setImportModalOpen, refreshProfiles, notify } = useApp();
  const [raw, setRaw] = useState("");
  const [busy, setBusy] = useState(false);

  const onImport = async () => {
    setBusy(true);
    try {
      const parsed = JSON.parse(raw) as JsonValue;
      const payload: JsonValue = Array.isArray(parsed) ? { profiles: parsed } : parsed;
      await api.importProfiles(payload);
      await refreshProfiles();
      setImportModalOpen(false);
      setRaw("");
      notify("Profiles imported.");
    } catch (error) {
      notify(errorMessage(error, "Could not import profiles."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={importModalOpen}
      onOpenChange={setImportModalOpen}
      title="Import profiles"
      description="Paste a Numera JSON profile export array or object."
      widthClass="max-w-[540px]"
    >
      <Textarea
        rows={9}
        value={raw}
        onChange={(e) => setRaw(e.target.value)}
        placeholder='[{ "name": "Imported profile", "os": "Windows" }]'
        className="font-mono text-[12px]"
      />
      <div className="mt-4 flex justify-end gap-2">
        <Button variant="outline" onClick={() => setImportModalOpen(false)}>
          Cancel
        </Button>
        <Button
          variant="primary"
          loading={busy}
          disabled={!raw.trim()}
          onClick={() => void onImport()}
        >
          Import profiles
        </Button>
      </div>
    </Dialog>
  );
}
