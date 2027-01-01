"use client";

import { useMemo, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import {
  ArrowDownUp,
  MoreHorizontal,
  Play,
  Plus,
  Search,
  SlidersHorizontal,
  Square,
  Table2,
  X,
} from "lucide-react";
import { api } from "@/api/endpoints";
import { BulkBar } from "@/components/profiles/BulkBar";
import { BulkEditDialog } from "@/components/profiles/BulkEditDialog";
import type { BulkModalMode } from "@/components/profiles/BulkEditDialog";
import { ColumnModal } from "@/components/profiles/ColumnModal";
import { ProfileRowMenu } from "@/components/profiles/ProfileRowMenu";
import { TrashTab } from "@/components/profiles/TrashTab";
import { Button, DropdownMenu } from "@/components/ui/primitives";
import { auditProfile, engineLabel } from "@/core";
import type { ProfileRecord } from "@/core/types";
import { useApp } from "@/lib/store";
import {
  avatarColor,
  avatarInitials,
  cn,
  formatRelativeTime,
  parseProxySummary,
  errorMessage,
} from "@/lib/utils";

type SortKey = "name" | "status" | "lastActive";

export function ProfilesView() {
  const {
    profiles,
    proxies,
    config,
    activeFolder,
    columns,
    selectedIds,
    toggleSelect,
    selectAll,
    clearSelection,
    drawerProfileId,
    setDrawerProfileId,
    openNewProfile,
    openEditProfile,
    setColumnModalOpen,
    launchProfile,
    stopProfile,
    deleteProfile,
    cloneProfile,
    updateProfileField,
    refreshProfiles,
    refreshTrash,
    trash,
    notify,
    askConfirm,
  } = useApp();

  const [tab, setTab] = useState<"active" | "trash">("active");
  const [searchOpen, setSearchOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [sortKey, setSortKey] = useState<SortKey>("name");
  const [sortAsc, setSortAsc] = useState(true);
  const [editingNoteId, setEditingNoteId] = useState<string | null>(null);
  const [noteDraft, setNoteDraft] = useState("");
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState("");
  const [bulkModal, setBulkModal] = useState<BulkModalMode>(null);
  const [bulkValue, setBulkValue] = useState("");
  const scrollRef = useRef<HTMLDivElement>(null);

  const folders = useMemo(() => {
    const s = new Set<string>(config.folders ?? []);
    for (const p of profiles) {
      if (p.folder) {
        s.add(p.folder);
      }
    }
    return Array.from(s);
  }, [config.folders, profiles]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = profiles.filter((p) => {
      if (activeFolder !== "All profiles" && p.folder !== activeFolder) {
        return false;
      }
      if (!q) {
        return true;
      }
      return (
        p.name.toLowerCase().includes(q) ||
        (p.notes ?? "").toLowerCase().includes(q) ||
        (p.tags ?? []).some((t) => t.toLowerCase().includes(q)) ||
        (p.proxy?.host ?? "").toLowerCase().includes(q)
      );
    });
    list.sort((a, b) => {
      if (Boolean(a.pinned) !== Boolean(b.pinned)) {
        return a.pinned ? -1 : 1;
      }
      const av = String(a[sortKey] ?? "");
      const bv = String(b[sortKey] ?? "");
      const cmp = av.localeCompare(bv, undefined, { numeric: true, sensitivity: "base" });
      return sortAsc ? cmp : -cmp;
    });
    return list;
  }, [activeFolder, profiles, query, sortAsc, sortKey]);

  // oxlint-disable-next-line react/incompatible-library -- @tanstack/react-virtual API
  const virtualizer = useVirtualizer({
    count: filtered.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 52,
    overscan: 8,
  });

  const colSet = useMemo(() => new Set(columns), [columns]);
  const allChecked = filtered.length > 0 && filtered.every((p) => selectedIds.has(p.id));
  const selectedArr = useMemo(() => Array.from(selectedIds), [selectedIds]);

  const applyBulk = async () => {
    if (selectedArr.length === 0 || !bulkModal) {
      return;
    }
    try {
      let patch: Partial<ProfileRecord> = {};
      let targetIds = selectedArr;
      if (bulkModal === "folder") {
        patch = { folder: bulkValue };
      } else if (bulkModal === "tags") {
        patch = {
          tags: bulkValue
            .split(",")
            .map((x) => x.trim())
            .filter(Boolean),
        };
      } else if (bulkModal === "extensions") {
        patch = { extensions: bulkValue };
      } else if (bulkModal === "bookmarks") {
        patch = { bookmarks: bulkValue };
      } else if (bulkModal === "rename") {
        patch = { name: bulkValue.trim() };
      } else if (bulkModal === "proxy") {
        targetIds = filtered
          .filter((profile) => selectedIds.has(profile.id))
          .map((profile) => profile.id);
        if (targetIds.length === 0) {
          throw new Error("Select at least one visible profile.");
        }
        if (bulkValue !== "" && !proxies.some((proxy) => proxy.id === bulkValue)) {
          throw new Error("The selected proxy is no longer available. Choose another proxy.");
        }
        if (bulkValue === "") {
          patch = { proxy: null };
        }
      }
      if (bulkModal === "proxy" && bulkValue !== "") {
        await api.assignProxies({ proxyIds: [bulkValue], profileIds: targetIds });
      } else {
        await api.bulkUpdateProfiles(targetIds, patch);
      }
      await refreshProfiles();
      notify(`Updated ${targetIds.length} profile(s).`);
      setBulkModal(null);
      setBulkValue("");
    } catch (error) {
      notify(errorMessage(error, "Bulk update failed."), true);
    }
  };

  const bulkRun = async () => {
    try {
      await api.fleetSync(selectedArr, "start");
      await refreshProfiles();
      notify(`Started ${selectedArr.length} profile(s).`);
    } catch (error) {
      notify(errorMessage(error, "Could not start profiles."), true);
    }
  };

  const bulkStop = async () => {
    try {
      await api.fleetSync(selectedArr, "stop");
      await refreshProfiles();
      notify(`Stopped ${selectedArr.length} profile(s).`);
    } catch (error) {
      notify(errorMessage(error, "Could not stop profiles."), true);
    }
  };

  const bulkDelete = () => {
    askConfirm({
      title: `Move ${selectedArr.length} profile(s) to Trash?`,
      description: "You can restore them from the Trash tab later.",
      confirmLabel: "Move to Trash",
      danger: true,
      onConfirm: async () => {
        try {
          await api.deleteProfilesBulk(selectedArr, false);
          clearSelection();
          await Promise.all([refreshProfiles(), refreshTrash()]);
          notify(`Moved ${selectedArr.length} profile(s) to Trash.`);
        } catch (error) {
          notify(errorMessage(error, "Bulk delete failed."), true);
        }
      },
    });
  };

  const bulkFingerprint = async () => {
    try {
      for (const id of selectedArr) {
        await api.regenerateIdentity(id);
      }
      await refreshProfiles();
      notify(`Refreshed fingerprints for ${selectedArr.length} profile(s).`);
    } catch (error) {
      notify(errorMessage(error, "Could not refresh fingerprints."), true);
    }
  };

  const exportCookies = async (p: ProfileRecord) => {
    try {
      const res = await api.exportProfileCookies(p.id, "json");
      const blob = new Blob([res.content], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${p.name.replaceAll(/[^a-z0-9-_]+/gi, "-")}-cookies.json`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      notify(`Exported ${res.count} cookies.`);
    } catch (error) {
      notify(errorMessage(error, "Could not export cookies."), true);
    }
  };

  const gridCols = useMemo(() => {
    const parts = [
      "36px",
      "minmax(200px, 1.4fr)",
      "132px",
      "minmax(140px, 1fr)",
      "92px",
      "minmax(170px, 1.2fr)",
    ];
    if (colSet.has("tags")) {
      parts.push("130px");
    }
    if (colSet.has("folders")) {
      parts.push("110px");
    }
    if (colSet.has("os")) {
      parts.push("96px");
    }
    if (colSet.has("engine")) {
      parts.push("110px");
    }
    if (colSet.has("audit")) {
      parts.push("72px");
    }
    if (colSet.has("lastActive")) {
      parts.push("96px");
    }
    parts.push("88px");
    return parts.join(" ");
  }, [colSet]);

  return (
    <div className="flex-1 flex flex-col min-w-0 h-full bg-canvas overflow-hidden">
      {/* GoLogin 52px header strip */}
      <div className="h-[52px] shrink-0 flex items-center justify-between gap-3 px-4 border-b border-line-subtle">
        <div className="flex items-center gap-2 min-w-0">
          {searchOpen ? (
            <div className="flex items-center gap-1.5 rounded-[4px] border border-control bg-panel px-2 h-[30px] w-[220px]">
              <Search className="h-3.5 w-3.5 text-ink-muted shrink-0" />
              <input
                autoFocus
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search profiles..."
                className="flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink-muted"
              />
              <button
                type="button"
                aria-label="Close search"
                onClick={() => {
                  setQuery("");
                  setSearchOpen(false);
                }}
                className="text-ink-muted hover:text-ink cursor-pointer"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          ) : (
            <button
              type="button"
              aria-label="Search profiles"
              onClick={() => setSearchOpen(true)}
              className="h-8 w-8 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
            >
              <Search className="h-4 w-4" />
            </button>
          )}

          <button
            type="button"
            onClick={() => setTab("active")}
            className={cn(
              "h-[30px] px-3 rounded-[4px] text-[13px] font-normal cursor-pointer transition-colors",
              tab === "active"
                ? "bg-card text-ink border border-line"
                : "text-ink-2 hover:bg-hover hover:text-ink",
            )}
          >
            {activeFolder}
          </button>

          <button
            type="button"
            onClick={() => {
              setTab("trash");
              void refreshTrash();
            }}
            className={cn(
              "h-[30px] px-3 rounded-[4px] text-[13px] font-normal cursor-pointer transition-colors",
              tab === "trash"
                ? "bg-card text-ink border border-line"
                : "text-ink-2 hover:bg-hover hover:text-ink",
            )}
          >
            Trash{trash.length > 0 ? ` (${trash.length})` : ""}
          </button>

          <DropdownMenu.Root>
            <DropdownMenu.Trigger asChild>
              <button
                type="button"
                aria-label="Folder view options"
                className="h-7 w-7 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
              >
                <MoreHorizontal className="h-4 w-4" />
              </button>
            </DropdownMenu.Trigger>
            <DropdownMenu.Portal>
              <DropdownMenu.Content
                align="start"
                sideOffset={4}
                className="z-[80] min-w-[180px] rounded-[6px] border border-line bg-card p-1 shadow-[var(--menu-shadow)] text-[13px] text-ink"
              >
                <DropdownMenu.Item
                  onSelect={openNewProfile}
                  className="rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
                >
                  New profile
                </DropdownMenu.Item>
                <DropdownMenu.Item
                  onSelect={() => setColumnModalOpen(true)}
                  className="rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
                >
                  Customize columns
                </DropdownMenu.Item>
                <DropdownMenu.Item
                  onSelect={() => void refreshProfiles()}
                  className="rounded-[4px] px-2.5 py-1.5 hover:bg-hover outline-none cursor-pointer"
                >
                  Refresh list
                </DropdownMenu.Item>
              </DropdownMenu.Content>
            </DropdownMenu.Portal>
          </DropdownMenu.Root>
        </div>

        <button
          type="button"
          aria-label="Customize table columns"
          onClick={() => setColumnModalOpen(true)}
          className="h-8 w-8 inline-flex items-center justify-center rounded-[4px] text-ink-2 hover:bg-hover hover:text-ink cursor-pointer shrink-0"
        >
          <Table2 className="h-4 w-4" />
        </button>
      </div>

      {tab === "trash" ? (
        <TrashTab />
      ) : (
        <>
          <BulkBar
            count={selectedIds.size}
            onClear={clearSelection}
            onRun={() => void bulkRun()}
            onStop={() => void bulkStop()}
            onFolder={() => {
              setBulkValue(folders[0] ?? "");
              setBulkModal("folder");
            }}
            onProxy={() => {
              setBulkValue(proxies[0]?.id ?? "");
              setBulkModal("proxy");
            }}
            onTags={() => {
              setBulkValue("");
              setBulkModal("tags");
            }}
            onExtensions={() => {
              setBulkValue("");
              setBulkModal("extensions");
            }}
            onBookmarks={() => {
              setBulkValue("");
              setBulkModal("bookmarks");
            }}
            onRename={() => {
              setBulkValue("");
              setBulkModal("rename");
            }}
            onClone={() => {
              for (const id of selectedArr) {
                void cloneProfile(id);
              }
            }}
            onExport={() => {
              const subset = profiles.filter((p) => selectedIds.has(p.id));
              const blob = new Blob([JSON.stringify(subset, null, 2)], {
                type: "application/json",
              });
              const url = URL.createObjectURL(blob);
              const a = document.createElement("a");
              a.href = url;
              a.download = "numera-profiles-export.json";
              a.click();
              setTimeout(() => URL.revokeObjectURL(url), 1000);
              notify(`Exported ${subset.length} profile(s).`);
            }}
            onUpdateFingerprint={() => void bulkFingerprint()}
            onDelete={bulkDelete}
          />

          {/* Virtualized div table (GoLogin architecture) */}
          <div className="flex-1 flex flex-col min-h-0 overflow-x-auto">
            <div className="min-w-[880px] flex-1 flex flex-col min-h-0">
              {/* Header row */}
              <div
                className="grid items-center h-[38px] px-3 border-b border-line-subtle text-[12px] font-normal text-ink-header shrink-0"
                style={{ gridTemplateColumns: gridCols }}
              >
                <div className="flex items-center justify-center">
                  <input
                    type="checkbox"
                    aria-label="Select all profiles"
                    checked={allChecked}
                    onChange={() =>
                      allChecked ? clearSelection() : selectAll(filtered.map((p) => p.id))
                    }
                    className="h-3.5 w-3.5 accent-[var(--gl-cta)]"
                  />
                </div>
                <div className="flex items-center gap-2 pr-2">
                  <button
                    type="button"
                    onClick={() => {
                      if (sortKey === "name") {
                        setSortAsc((v) => !v);
                      } else {
                        setSortKey("name");
                        setSortAsc(true);
                      }
                    }}
                    className="inline-flex items-center gap-1 hover:text-ink cursor-pointer"
                  >
                    <span>Name</span>
                    <ArrowDownUp className="h-3 w-3" />
                  </button>
                  <button
                    type="button"
                    aria-label="Quick add profile"
                    onClick={openNewProfile}
                    className="h-5 w-5 inline-flex items-center justify-center rounded-[3px] hover:bg-hover hover:text-ink cursor-pointer"
                  >
                    <Plus className="h-3.5 w-3.5" />
                  </button>
                </div>
                <div>State</div>
                <div>Notes</div>
                <button
                  type="button"
                  onClick={() => {
                    if (sortKey === "status") {
                      setSortAsc((v) => !v);
                    } else {
                      setSortKey("status");
                      setSortAsc(true);
                    }
                  }}
                  className="text-left hover:text-ink cursor-pointer"
                >
                  Status
                </button>
                <div>Proxy &amp; Location</div>
                {colSet.has("tags") ? <div>Tags</div> : null}
                {colSet.has("folders") ? <div>Folder</div> : null}
                {colSet.has("os") ? <div>OS</div> : null}
                {colSet.has("engine") ? <div>Engine</div> : null}
                {colSet.has("audit") ? <div>Audit</div> : null}
                {colSet.has("lastActive") ? <div>Last Active</div> : null}
                <div />
              </div>

              {/* Body */}
              <div ref={scrollRef} className="flex-1 overflow-y-auto">
                {filtered.length === 0 ? (
                  <div className="py-20 text-center space-y-3">
                    <p className="text-[14px] text-ink-2">
                      {query
                        ? "No profiles match your search."
                        : "Create your first browser profile to get started."}
                    </p>
                    {!query ? (
                      <Button variant="primary" onClick={openNewProfile}>
                        <Plus className="h-4 w-4" />
                        Add profile
                      </Button>
                    ) : null}
                  </div>
                ) : (
                  <div
                    className="relative w-full"
                    style={{ height: `${virtualizer.getTotalSize()}px` }}
                  >
                    {virtualizer.getVirtualItems().map((vRow) => {
                      const p = filtered[vRow.index];
                      if (!p) {
                        return null;
                      }
                      const running = p.status === "running";
                      const selected = selectedIds.has(p.id);
                      const drawerOpen = drawerProfileId === p.id;
                      const audit = colSet.has("audit") ? auditProfile(p) : null;

                      return (
                        <div
                          key={p.id}
                          data-index={vRow.index}
                          onClick={() => setDrawerProfileId(p.id)}
                          className={cn(
                            "group absolute left-0 right-0 grid items-center h-[52px] px-3 border-b border-line-subtle text-[14px] font-normal text-ink-row hover:bg-hover/65 transition-colors cursor-pointer",
                            (selected || drawerOpen) && "bg-hover/85",
                          )}
                          style={{
                            transform: `translateY(${vRow.start}px)`,
                            gridTemplateColumns: gridCols,
                          }}
                        >
                          <div
                            className="flex items-center justify-center"
                            onClick={(e) => e.stopPropagation()}
                          >
                            <input
                              type="checkbox"
                              aria-label={`Select ${p.name}`}
                              checked={selected}
                              onChange={() => toggleSelect(p.id)}
                              className="h-3.5 w-3.5 accent-[var(--gl-cta)]"
                            />
                          </div>

                          {/* Name + avatar */}
                          <div className="flex items-center gap-2.5 min-w-0 pr-2">
                            <span
                              className="h-6 w-6 rounded-full inline-flex items-center justify-center text-[10px] font-medium text-white shrink-0"
                              style={{ backgroundColor: avatarColor(p.id) }}
                            >
                              {avatarInitials(p.name)}
                            </span>
                            {renamingId === p.id ? (
                              <input
                                autoFocus
                                value={renameDraft}
                                onClick={(e) => e.stopPropagation()}
                                onChange={(e) => setRenameDraft(e.target.value)}
                                onBlur={() => {
                                  if (renameDraft.trim() && renameDraft.trim() !== p.name) {
                                    void updateProfileField(p.id, { name: renameDraft.trim() });
                                  }
                                  setRenamingId(null);
                                }}
                                onKeyDown={(e) => {
                                  if (e.key === "Enter") {
                                    (e.target as HTMLInputElement).blur();
                                  }
                                  if (e.key === "Escape") {
                                    setRenamingId(null);
                                  }
                                }}
                                className="h-7 px-2 rounded-[4px] border border-accent-text bg-panel text-[13px] text-ink outline-none w-full"
                              />
                            ) : (
                              <span
                                onDoubleClick={(e) => {
                                  e.stopPropagation();
                                  setRenamingId(p.id);
                                  setRenameDraft(p.name);
                                }}
                                className="truncate text-ink-row font-medium"
                              >
                                {p.name}
                              </span>
                            )}
                          </div>

                          {/* State + Run/Stop */}
                          <div
                            className="flex items-center gap-2"
                            onClick={(e) => e.stopPropagation()}
                          >
                            <button
                              type="button"
                              onClick={() =>
                                void (running ? stopProfile(p.id) : launchProfile(p.id))
                              }
                              className={cn(
                                "h-[24px] px-2.5 rounded-[4px] border text-[12px] leading-[16px] font-normal inline-flex items-center gap-1 cursor-pointer transition-colors",
                                running
                                  ? "border-danger/55 text-danger hover:bg-danger/10"
                                  : "border-[var(--gl-run-bd)] text-[var(--gl-run-fg)] hover:bg-accent-dim",
                              )}
                            >
                              {running ? (
                                <>
                                  <Square className="h-3 w-3" />
                                  Stop
                                </>
                              ) : (
                                <>
                                  <Play className="h-3 w-3" />
                                  Run
                                </>
                              )}
                            </button>
                          </div>

                          {/* Inline Notes */}
                          <div
                            className="min-w-0 pr-2"
                            onClick={(e) => {
                              e.stopPropagation();
                              setEditingNoteId(p.id);
                              setNoteDraft(p.notes ?? "");
                            }}
                          >
                            {editingNoteId === p.id ? (
                              <input
                                autoFocus
                                value={noteDraft}
                                onChange={(e) => setNoteDraft(e.target.value)}
                                onBlur={() => {
                                  if (noteDraft !== (p.notes ?? "")) {
                                    void updateProfileField(p.id, { notes: noteDraft });
                                  }
                                  setEditingNoteId(null);
                                }}
                                onKeyDown={(e) => {
                                  if (e.key === "Enter") {
                                    (e.target as HTMLInputElement).blur();
                                  }
                                  if (e.key === "Escape") {
                                    setEditingNoteId(null);
                                  }
                                }}
                                className="h-7 w-full px-2 rounded-[4px] border border-accent-text bg-panel text-[12px] text-ink outline-none"
                              />
                            ) : (
                              <span className="text-[12px] text-ink-2 truncate block">
                                {p.notes || (
                                  <span className="opacity-0 group-hover:opacity-60">Add note</span>
                                )}
                              </span>
                            )}
                          </div>

                          {/* Status */}
                          <div className="flex items-center gap-1.5 text-[12px] text-ink-2">
                            <span
                              className={cn(
                                "h-2 w-2 rounded-full",
                                running ? "bg-ok" : "border border-ink-muted",
                              )}
                            />
                            <span>{running ? "running" : "ready"}</span>
                          </div>

                          {/* Proxy & Location */}
                          <div className="flex items-center gap-1.5 min-w-0 pr-2 text-[12px] text-ink-2">
                            {p.proxy?.host ? (
                              <>
                                {p.proxy.country ? (
                                  <span className="inline-flex items-center rounded-[3px] border border-line bg-panel px-1 py-0 font-mono text-[10px] uppercase text-ink-2 shrink-0">
                                    {p.proxy.country}
                                  </span>
                                ) : null}
                                <span className="truncate">{parseProxySummary(p.proxy)}</span>
                              </>
                            ) : (
                              <span className="text-ink-muted">No proxy</span>
                            )}
                          </div>

                          {colSet.has("tags") ? (
                            <div className="flex items-center gap-1 overflow-hidden pr-2">
                              {(p.tags ?? []).slice(0, 2).map((t) => (
                                <span
                                  key={t}
                                  className="rounded-[3px] bg-card border border-line-subtle px-1.5 py-0.5 text-[11px] text-ink-2 truncate"
                                >
                                  {t}
                                </span>
                              ))}
                            </div>
                          ) : null}
                          {colSet.has("folders") ? (
                            <div className="text-[12px] text-ink-2 truncate pr-2">{p.folder}</div>
                          ) : null}
                          {colSet.has("os") ? (
                            <div className="text-[12px] text-ink-2 truncate">{p.os}</div>
                          ) : null}
                          {colSet.has("engine") ? (
                            <div className="text-[12px] text-ink-2 truncate">
                              {engineLabel(p.engine)}
                            </div>
                          ) : null}
                          {colSet.has("audit") && audit ? (
                            <div
                              className={cn(
                                "text-[12px] tabular-nums",
                                audit.grade === "good"
                                  ? "text-ok"
                                  : audit.grade === "warn"
                                    ? "text-warn"
                                    : "text-danger",
                              )}
                            >
                              {audit.score}%
                            </div>
                          ) : null}
                          {colSet.has("lastActive") ? (
                            <div className="text-[12px] text-ink-muted truncate">
                              {formatRelativeTime(p.lastActive)}
                            </div>
                          ) : null}

                          {/* Hover action cluster */}
                          <div
                            className="flex items-center justify-end gap-1"
                            onClick={(e) => e.stopPropagation()}
                          >
                            <button
                              type="button"
                              aria-label={`Quick settings for ${p.name}`}
                              onClick={() => setDrawerProfileId(p.id)}
                              className="h-7 px-2 rounded-[4px] inline-flex items-center gap-1 text-[12px] text-ink-2 hover:bg-hover hover:text-ink opacity-0 group-hover:opacity-100 focus:opacity-100 cursor-pointer"
                            >
                              <SlidersHorizontal className="h-3.5 w-3.5" />
                            </button>
                            <ProfileRowMenu
                              profile={p}
                              folders={folders}
                              onRun={() => void launchProfile(p.id)}
                              onStop={() => void stopProfile(p.id)}
                              onOpenDrawer={() => setDrawerProfileId(p.id)}
                              onEdit={() => openEditProfile(p)}
                              onClone={() => void cloneProfile(p.id)}
                              onTogglePin={() =>
                                void updateProfileField(p.id, { pinned: !p.pinned })
                              }
                              onExportCookies={() => void exportCookies(p)}
                              onMoveFolder={(folder) =>
                                void updateProfileField(p.id, { folder }, `Moved to ${folder}.`)
                              }
                              onDelete={() => void deleteProfile(p.id)}
                            />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            </div>
          </div>
        </>
      )}

      <ColumnModal />

      <BulkEditDialog
        mode={bulkModal}
        value={bulkValue}
        selectedCount={selectedArr.length}
        folders={folders}
        proxies={proxies}
        onChangeValue={setBulkValue}
        onClose={() => setBulkModal(null)}
        onApply={() => void applyBulk()}
      />
    </div>
  );
}
