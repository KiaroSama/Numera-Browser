"use client";

import { useState } from "react";
import { EditorAdvancedTab } from "@/components/editor/EditorAdvancedTab";
import {
  EditorBookmarksTab,
  EditorCookiesTab,
  EditorExtensionsTab,
  EditorGeolocationTab,
  EditorOverviewTab,
  EditorProxyTab,
  EditorTimezoneTab,
} from "@/components/editor/EditorTabs";
import type { EditorTabId } from "@/components/editor/EditorTabs";
import { ProfileSummary } from "@/components/editor/ProfileSummary";
import { EditorProbesPanel } from "@/components/editor/EditorProbesTab";
import { Button, Input, Select } from "@/components/ui/primitives";
import type { ProfileRecord } from "@/core/types";
import { useApp } from "@/lib/store";
import { cn } from "@/lib/utils";

const TABS: Array<{ id: EditorTabId; label: string }> = [
  { id: "overview", label: "Overview" },
  { id: "proxy", label: "Proxy" },
  { id: "timezone", label: "Timezone" },
  { id: "extensions", label: "Extensions" },
  { id: "bookmarks", label: "Bookmarks" },
  { id: "geolocation", label: "Geolocation" },
  { id: "cookies", label: "Cookies" },
  { id: "advanced", label: "Advanced" },
];

/** GoLogin-exact New/Edit Browser Profile layout with Profile Summary & sticky footer. */
export function ProfileEditor() {
  const { editorDraft, setEditorDraft, closeEditor, saveEditorProfile, config, profiles } =
    useApp();
  const [tab, setTab] = useState<EditorTabId>("overview");
  const [saving, setSaving] = useState(false);

  if (!editorDraft) {
    return null;
  }

  const folders = Array.from(
    new Set([...(config.folders ?? []), ...profiles.map((p) => p.folder).filter(Boolean)]),
  );

  const update = (patch: Partial<ProfileRecord>) => {
    setEditorDraft((prev) => (prev ? { ...prev, ...patch } : prev));
  };

  const onSave = async () => {
    setSaving(true);
    await saveEditorProfile(editorDraft);
    setSaving(false);
  };

  return (
    <div className="flex-1 flex flex-col min-w-0 h-full bg-canvas overflow-hidden">
      <div className="flex-1 overflow-y-auto px-8 py-6">
        <div className="flex items-start justify-between gap-10 max-w-[1280px]">
          <div className="flex-1 min-w-0 space-y-5">
            <h1 className="text-[20px] font-normal text-ink">
              {editorDraft._new ? "New Browser Profile" : "Edit Browser Profile"}
            </h1>

            {/* Name + Folder row */}
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 max-w-[580px]">
              <Input
                value={editorDraft.name}
                onChange={(e) => update({ name: e.target.value })}
                placeholder="Profile name"
                aria-label="Profile name"
              />
              <Select
                value={editorDraft.folder}
                onChange={(e) => update({ folder: e.target.value })}
                aria-label="Profile folder"
              >
                <option value="">No folder</option>
                {folders.map((f) => (
                  <option key={f} value={f}>
                    {f}
                  </option>
                ))}
              </Select>
            </div>

            {/* Horizontal underline tabs */}
            <div
              role="tablist"
              aria-label="Profile configuration sections"
              className="flex items-center gap-5 border-b border-line-subtle overflow-x-auto"
            >
              {TABS.map((t) => {
                const active = tab === t.id;
                return (
                  <button
                    key={t.id}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    onClick={() => setTab(t.id)}
                    className={cn(
                      "pb-2.5 text-[13px] font-normal whitespace-nowrap border-b-2 transition-colors cursor-pointer",
                      active
                        ? "text-accent-text border-accent-text"
                        : "text-ink-2 border-transparent hover:text-ink",
                    )}
                  >
                    {t.label}
                  </button>
                );
              })}
            </div>

            {/* Active tab panel */}
            <div className="pt-2">
              {tab === "overview" ? (
                <EditorOverviewTab draft={editorDraft} update={update} />
              ) : null}
              {tab === "proxy" ? <EditorProxyTab draft={editorDraft} update={update} /> : null}
              {tab === "timezone" ? (
                <EditorTimezoneTab draft={editorDraft} update={update} />
              ) : null}
              {tab === "extensions" ? (
                <EditorExtensionsTab draft={editorDraft} update={update} />
              ) : null}
              {tab === "bookmarks" ? (
                <EditorBookmarksTab draft={editorDraft} update={update} />
              ) : null}
              {tab === "geolocation" ? (
                <EditorGeolocationTab draft={editorDraft} update={update} />
              ) : null}
              {tab === "cookies" ? (
                <div className="space-y-6">
                  <EditorCookiesTab draft={editorDraft} />
                  <EditorProbesPanel draft={editorDraft} />
                </div>
              ) : null}
              {tab === "advanced" ? (
                <EditorAdvancedTab draft={editorDraft} update={update} />
              ) : null}
            </div>
          </div>

          <ProfileSummary draft={editorDraft} />
        </div>
      </div>

      {/* Bottom-left sticky action bar matching GoLogin */}
      <div className="shrink-0 flex items-center gap-2.5 px-8 py-3 border-t border-line-subtle bg-canvas">
        <Button variant="primary" loading={saving} onClick={() => void onSave()}>
          {editorDraft._new ? "Create Profile" : "Save changes"}
        </Button>
        <Button variant="outline" onClick={closeEditor}>
          Cancel
        </Button>
      </div>
    </div>
  );
}
