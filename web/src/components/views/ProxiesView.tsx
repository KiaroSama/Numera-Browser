"use client";

import { useMemo, useState } from "react";
import { Archive, CheckCircle2, Download, Plus, RefreshCw, RotateCw, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Badge, Button, Dialog, Textarea } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { cn, errorMessage } from "@/lib/utils";

export function ProxiesView() {
  const { proxies, refreshProxies, notify, askConfirm } = useApp();
  const [tab, setTab] = useState<"all" | "errors" | "archive">("all");
  const [selected, setSelected] = useState<Set<string>>(() => new Set());
  const [addOpen, setAddOpen] = useState(false);
  const [importText, setImportText] = useState("");
  const [busy, setBusy] = useState(false);

  const visible = useMemo(() => {
    return proxies.filter((p) => {
      if (tab === "archive") {
        return p.archived === true;
      }
      if (tab === "errors") {
        return p.archived !== true && p.status === "failed";
      }
      return p.archived !== true;
    });
  }, [proxies, tab]);

  const toggle = (id: string) => {
    setSelected((prev) => {
      const n = new Set(prev);
      if (n.has(id)) {
        n.delete(id);
      } else {
        n.add(id);
      }
      return n;
    });
  };

  const addProxies = async () => {
    setBusy(true);
    try {
      const res = await api.addProxiesText(importText);
      await refreshProxies();
      setImportText("");
      setAddOpen(false);
      notify(`Added ${res.added} proxy(ies). Pool now has ${res.total}.`);
    } catch (error) {
      notify(errorMessage(error, "Could not add proxies."), true);
    } finally {
      setBusy(false);
    }
  };

  const checkOne = async (id: string) => {
    try {
      await api.testProxy(id);
      await refreshProxies();
      notify("Proxy checked.");
    } catch (error) {
      notify(errorMessage(error, "Proxy check failed."), true);
    }
  };

  // A refresh can move a tested proxy out of the Errors tab without changing tabs.
  // All pool actions must use only the selected rows still visible in this view.
  const selectedArr = visible.flatMap((p) => (p.id && selected.has(p.id) ? [p.id] : []));

  const bulkTest = async () => {
    const ids =
      selectedArr.length > 0 ? selectedArr : visible.map((p) => p.id ?? "").filter(Boolean);
    if (ids.length === 0) {
      return;
    }
    try {
      const res = await api.testProxies(ids);
      await refreshProxies();
      notify(`Tested ${res.tested}: ${res.ok} reachable.`);
    } catch (error) {
      notify(errorMessage(error, "Proxy test failed."), true);
    }
  };

  const bulkArchive = async () => {
    if (selectedArr.length === 0) {
      return;
    }
    const archive = tab !== "archive";
    try {
      await api.archiveProxies(selectedArr, archive);
      setSelected(new Set());
      await refreshProxies();
      notify(`${archive ? "Archived" : "Restored"} ${selectedArr.length} proxy(ies).`);
    } catch (error) {
      notify(errorMessage(error, "Could not update proxies."), true);
    }
  };

  const bulkDelete = () => {
    if (selectedArr.length === 0) {
      return;
    }
    askConfirm({
      title: `Delete ${selectedArr.length} proxy(ies)?`,
      description: "Profiles using these proxies keep their saved host details.",
      confirmLabel: "Delete",
      danger: true,
      onConfirm: async () => {
        try {
          await api.deleteProxies(selectedArr);
          setSelected(new Set());
          await refreshProxies();
          notify("Proxies deleted.");
        } catch (error) {
          notify(errorMessage(error, "Could not delete proxies."), true);
        }
      },
    });
  };

  const exportSelected = async () => {
    const ids =
      selectedArr.length > 0 ? selectedArr : visible.map((p) => p.id ?? "").filter(Boolean);
    if (ids.length === 0) {
      return;
    }
    try {
      const res = await api.exportProxies(ids);
      const blob = new Blob([res.text], { type: "text/plain" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `numera-proxies-${res.count}.txt`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      notify(`Exported ${res.count} proxy(ies).`);
    } catch (error) {
      notify(errorMessage(error, "Could not export proxies."), true);
    }
  };

  return (
    <div className="flex-1 flex flex-col min-w-0 h-full bg-canvas overflow-hidden">
      {/* Top local summary strip (cloud store cards omitted per A4) */}
      <div className="px-5 pt-4 pb-3 border-b border-line-subtle flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-4">
          <div className="rounded-[6px] border border-line bg-card px-4 py-2.5 flex items-center gap-4">
            <div>
              <div className="text-[11px] uppercase tracking-wider text-ink-muted">
                Custom proxy
              </div>
              <div className="text-[15px] text-ink tabular-nums">
                {proxies.filter((p) => !p.archived).length} proxies
              </div>
            </div>
            <button
              type="button"
              onClick={() => setAddOpen(true)}
              aria-label="Add custom proxy"
              className="h-7 w-7 rounded-full border border-control inline-flex items-center justify-center text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
            >
              <Plus className="h-4 w-4" />
            </button>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() =>
              void api.assignProxies().then(() => {
                void refreshProxies();
                notify("Assigned proxies across profiles.");
              })
            }
          >
            Auto-assign
          </Button>
          <Button variant="outline" size="sm" onClick={() => void exportSelected()}>
            <Download className="h-3.5 w-3.5" />
            Export
          </Button>
          <Button variant="primary" size="sm" onClick={() => setAddOpen(true)}>
            <Plus className="h-3.5 w-3.5" />
            Add Proxy
          </Button>
        </div>
      </div>

      {/* Tabs + bulk actions */}
      <div className="h-[46px] shrink-0 px-5 flex items-center justify-between border-b border-line-subtle">
        <div className="flex items-center gap-1">
          {(
            [
              ["all", "All proxies"],
              ["errors", "Errors"],
              ["archive", "Archive"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => {
                setTab(id);
                setSelected(new Set());
              }}
              className={cn(
                "h-[28px] px-3 rounded-[4px] text-[13px] cursor-pointer",
                tab === id
                  ? "bg-card text-ink border border-line"
                  : "text-ink-2 hover:bg-hover hover:text-ink",
              )}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1.5">
          <Button variant="ghost" size="sm" onClick={() => void bulkTest()}>
            <CheckCircle2 className="h-3.5 w-3.5" />
            Test {selectedArr.length > 0 ? `(${selectedArr.length})` : "all"}
          </Button>
          {selectedArr.length > 0 ? (
            <>
              <Button variant="ghost" size="sm" onClick={() => void bulkArchive()}>
                <Archive className="h-3.5 w-3.5" />
                {tab === "archive" ? "Restore" : "Archive"}
              </Button>
              <Button variant="danger" size="sm" onClick={bulkDelete}>
                <Trash2 className="h-3.5 w-3.5" />
                Delete
              </Button>
            </>
          ) : null}
        </div>
      </div>

      {/* Table */}
      <div className="flex-1 overflow-auto">
        {visible.length === 0 ? (
          <div className="py-16 text-center text-[13px] text-ink-muted">
            No proxies in this view. Add one with the button above.
          </div>
        ) : (
          <table className="w-full min-w-[760px] text-left border-collapse">
            <thead className="sticky top-0 bg-canvas border-b border-line-subtle text-[12px] text-ink-header">
              <tr>
                <th className="w-10 px-4 py-2.5">
                  <input
                    type="checkbox"
                    aria-label="Select all proxies"
                    checked={visible.length > 0 && visible.every((p) => p.id && selected.has(p.id))}
                    onChange={(e) =>
                      setSelected(
                        e.target.checked
                          ? new Set(visible.map((p) => p.id ?? "").filter(Boolean))
                          : new Set(),
                      )
                    }
                    className="h-3.5 w-3.5 accent-[var(--gl-cta)]"
                  />
                </th>
                <th className="px-3 py-2.5 font-normal">Name</th>
                <th className="px-3 py-2.5 font-normal">State</th>
                <th className="px-3 py-2.5 font-normal">Profiles</th>
                <th className="px-3 py-2.5 font-normal">Location</th>
                <th className="px-3 py-2.5 font-normal">Host</th>
                <th className="px-3 py-2.5 font-normal">Port</th>
                <th className="px-3 py-2.5 font-normal">Type</th>
                <th className="px-3 py-2.5 font-normal">Login</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-line-subtle text-[13px] text-ink-row">
              {visible.map((p) => {
                const pid = p.id ?? `${p.host}:${p.port}`;
                return (
                  <tr key={pid} className="hover:bg-hover/60">
                    <td className="px-4 py-2.5">
                      <input
                        type="checkbox"
                        checked={p.id ? selected.has(p.id) : false}
                        onChange={() => p.id && toggle(p.id)}
                        className="h-3.5 w-3.5 accent-[var(--gl-cta)]"
                      />
                    </td>
                    <td className="px-3 py-2.5 text-ink">{p.label || p.host}</td>
                    <td className="px-3 py-2.5">
                      <div className="flex items-center gap-2">
                        <Button
                          variant="outline"
                          size="sm"
                          onClick={() => p.id && void checkOne(p.id)}
                        >
                          <RefreshCw className="h-3 w-3" />
                          Check proxy
                        </Button>
                        {p.rotateUrl ? (
                          <Button
                            variant="ghost"
                            size="sm"
                            aria-label={`Rotate ${p.label || p.host}`}
                            onClick={() =>
                              p.id &&
                              void api
                                .rotateProxy(p.id)
                                .then(() => {
                                  void refreshProxies();
                                  notify("Proxy IP rotated.");
                                })
                                .catch((error: Error) => notify(error.message, true))
                            }
                          >
                            <RotateCw className="h-3 w-3" />
                          </Button>
                        ) : null}
                        {p.status === "failed" ? (
                          <Badge tone="danger">Failed</Badge>
                        ) : p.lastCheck?.ip ? (
                          <Badge tone="ok">{p.lastCheck.ip}</Badge>
                        ) : null}
                      </div>
                    </td>
                    <td className="px-3 py-2.5 tabular-nums">{p.profiles ?? 0}</td>
                    <td className="px-3 py-2.5">
                      {p.country ? (
                        <span className="inline-flex items-center rounded-[3px] border border-line bg-panel px-1.5 py-0.5 font-mono text-[10px] uppercase text-ink-2">
                          {p.country}
                        </span>
                      ) : (
                        <span className="text-ink-muted">—</span>
                      )}
                    </td>
                    <td className="px-3 py-2.5 font-mono text-[12px]">{p.host}</td>
                    <td className="px-3 py-2.5 tabular-nums">{p.port}</td>
                    <td className="px-3 py-2.5 uppercase text-[11px]">{p.type}</td>
                    <td className="px-3 py-2.5 text-ink-2 truncate max-w-[160px]">
                      {p.user || "—"}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>

      <Dialog
        open={addOpen}
        onOpenChange={setAddOpen}
        title="Add proxies"
        description="Paste one proxy per line (host:port, host:port:user:pass, user:pass@host:port, or URL)."
      >
        <div className="space-y-4">
          <Textarea
            rows={7}
            value={importText}
            onChange={(e) => setImportText(e.target.value)}
            placeholder="socks5://user:pass@127.0.0.1:1080"
            className="font-mono text-[12px]"
          />
          <div className="flex justify-end gap-2">
            <Button variant="outline" onClick={() => setAddOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              loading={busy}
              disabled={!importText.trim()}
              onClick={() => void addProxies()}
            >
              Add proxies
            </Button>
          </div>
        </div>
      </Dialog>
    </div>
  );
}
