"use client";

import { useState } from "react";
import { Plus, Puzzle, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button, Input } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

export function ExtensionsView() {
  const { config, extensions, profiles, refreshExtensions, refreshProfiles, refreshAll, notify } =
    useApp();
  const [entry, setEntry] = useState("");
  const [busy, setBusy] = useState(false);
  const [needsProfileRefresh, setNeedsProfileRefresh] = useState(false);

  const defaultExts = config.default_extensions ?? [];

  const add = async () => {
    const val = entry.trim();
    if (!val) {
      return;
    }
    setBusy(true);
    try {
      if (/^https?:\/\//i.test(val)) {
        const res = await api.installExtension(val);
        notify(`${res.reused ? "Already installed" : "Installed"}: ${res.name}`);
      } else {
        const next = Array.from(new Set([...defaultExts, val]));
        await api.saveConfig({ default_extensions: next });
        notify("Extension folder added to defaults.");
      }
      setEntry("");
      await Promise.all([refreshExtensions(), refreshAll()]);
    } catch (error) {
      notify(errorMessage(error, "Could not add extension."), true);
    } finally {
      setBusy(false);
    }
  };

  const remove = async (target: string) => {
    try {
      const next = defaultExts.filter((p) => p !== target);
      await api.saveConfig({ default_extensions: next });
      await Promise.all([refreshExtensions(), refreshAll()]);
      notify("Extension removed from defaults.");
    } catch (error) {
      notify(errorMessage(error, "Could not remove extension."), true);
    }
  };

  const applyAll = async () => {
    if (defaultExts.length === 0 || needsProfileRefresh) {
      return;
    }
    setBusy(true);
    try {
      // A failed reconciliation (or navigation away from this view) can leave
      // the app's previous profile snapshot stale. Never apply from that list.
      let currentProfiles;
      try {
        currentProfiles = await api.listProfiles();
        if (!Array.isArray(currentProfiles)) {
          throw new Error("Invalid profile list.");
        }
      } catch (error) {
        notify(
          `Could not read current profiles: ${errorMessage(error, "Unknown read error.")}`,
          true,
        );
        return;
      }
      let updated = 0;
      let updateError: string | undefined;
      try {
        for (const p of currentProfiles) {
          const current = (p.extensions ?? "")
            .split("\n")
            .map((s) => s.trim())
            .filter(Boolean);
          const missing = defaultExts.filter((e) => !current.includes(e));
          if (missing.length === 0) {
            continue;
          }
          await api.updateProfile(p.id, { extensions: [...current, ...missing].join("\n") });
          updated += 1;
        }
      } catch (error) {
        updateError = errorMessage(error, "Couldn't apply extensions.");
      }
      const summary = `Applied default extensions to ${updated} profile(s).`;
      const result = updateError === undefined ? summary : `${summary} Stopped: ${updateError}`;
      try {
        // An earlier write may already be committed even when a later request fails.
        await refreshProfiles();
        notify(result, updateError !== undefined);
      } catch (error) {
        setNeedsProfileRefresh(true);
        notify(
          `${result} Could not refresh profiles: ${errorMessage(error, "Unknown refresh error.")}`,
          true,
        );
      }
    } finally {
      setBusy(false);
    }
  };

  const reconcileProfiles = async () => {
    setBusy(true);
    try {
      await refreshProfiles();
      setNeedsProfileRefresh(false);
    } catch (error) {
      notify(errorMessage(error, "Could not refresh profiles."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[780px] space-y-6">
        <div>
          <h1 className="text-[20px] font-normal text-ink">Extensions</h1>
          <p className="mt-1 text-[13px] text-ink-2">
            Install extensions by URL or register unpacked local folders as defaults for profiles.
          </p>
        </div>

        <div className="flex gap-2">
          <Input
            value={entry}
            onChange={(e) => setEntry(e.target.value)}
            placeholder="Paste extension URL or local folder path"
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                void add();
              }
            }}
          />
          <Button
            variant="primary"
            loading={busy}
            disabled={!entry.trim()}
            onClick={() => void add()}
          >
            <Plus className="h-4 w-4" />
            Add extension
          </Button>
        </div>

        <section className="space-y-2">
          <div className="flex items-center justify-between pb-2 border-b border-line-subtle">
            <h2 className="text-[13px] font-medium text-ink">
              Default extensions ({defaultExts.length})
            </h2>
            {needsProfileRefresh ? (
              <Button
                variant="outline"
                size="sm"
                disabled={busy}
                onClick={() => void reconcileProfiles()}
              >
                Refresh profiles
              </Button>
            ) : defaultExts.length > 0 && profiles.length > 0 ? (
              <Button variant="outline" size="sm" disabled={busy} onClick={() => void applyAll()}>
                Apply to all profiles
              </Button>
            ) : null}
          </div>
          {defaultExts.length === 0 ? (
            <p className="py-6 text-[13px] text-ink-muted">No default extensions configured.</p>
          ) : (
            <div className="divide-y divide-line-subtle">
              {defaultExts.map((extPath) => (
                <div key={extPath} className="flex items-center justify-between gap-3 py-2.5">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <Puzzle className="h-4 w-4 text-ink-2 shrink-0" />
                    <span className="text-[13px] font-mono text-ink-row truncate">{extPath}</span>
                  </div>
                  <Button variant="ghost" size="sm" onClick={() => void remove(extPath)}>
                    <Trash2 className="h-3.5 w-3.5 text-danger" />
                    Remove
                  </Button>
                </div>
              ))}
            </div>
          )}
        </section>

        {extensions.length > 0 ? (
          <section className="space-y-2">
            <h2 className="text-[13px] font-medium text-ink pb-2 border-b border-line-subtle">
              Installed catalog ({extensions.length})
            </h2>
            <div className="divide-y divide-line-subtle">
              {extensions.map((ext) => (
                <div key={ext.path} className="py-2.5 text-[13px]">
                  <div className="text-ink">{ext.name || ext.path}</div>
                  <div className="text-[11px] font-mono text-ink-muted truncate">{ext.path}</div>
                </div>
              ))}
            </div>
          </section>
        ) : null}
      </div>
    </div>
  );
}
