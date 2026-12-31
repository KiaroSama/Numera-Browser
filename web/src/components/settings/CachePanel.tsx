"use client";

import { useCallback, useEffect, useState } from "react";
import { RefreshCw } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button } from "@/components/ui/primitives";
import type { CacheInventory } from "@/core/types";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

export function CachePanel() {
  const { notify } = useApp();
  const [cache, setCache] = useState<CacheInventory | null>(null);
  const [busy, setBusy] = useState(false);

  const loadCache = useCallback(async () => {
    setBusy(true);
    try {
      setCache(await api.getCacheInventory());
    } catch {
      setCache(null);
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    api
      .getCacheInventory()
      .then((res) => {
        if (active) {
          setCache(res);
        }
      })
      .catch(() => {
        if (active) {
          setCache(null);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const cleanCache = async () => {
    setBusy(true);
    try {
      const res = await api.cleanCache();
      await loadCache();
      notify(
        `Removed ${String(res.removed_items ?? 0)} stale item(s), freed ${String(res.formatted_freed ?? "0 B")}.`,
      );
    } catch (error) {
      notify(errorMessage(error, "Couldn't clean cache."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-[20px] font-normal text-ink">Cache settings</h1>
        <p className="mt-1 text-[13px] text-ink-2">
          Remove stale local caches and temporary browser files without deleting profiles.
        </p>
      </div>
      <div className="space-y-1">
        <div className="text-[12px] text-ink-2">Storage on disk</div>
        <div className="text-[20px] text-ink tabular-nums">{cache?.formatted_size ?? "—"}</div>
      </div>
      {cache?.categories && cache.categories.length > 0 ? (
        <div className="divide-y divide-line-subtle border-t border-line-subtle">
          {cache.categories.map((cat) => (
            <div key={cat.id} className="flex items-center justify-between py-2 text-[13px]">
              <span className="text-ink-row">{cat.label}</span>
              <span className="text-ink-muted tabular-nums">
                {cat.item_count} item(s) · {(cat.bytes / 1024).toFixed(1)} KB
              </span>
            </div>
          ))}
        </div>
      ) : null}
      <div className="flex gap-2">
        <Button variant="primary" loading={busy} onClick={() => void cleanCache()}>
          Clear storage
        </Button>
        <Button variant="outline" disabled={busy} onClick={() => void loadCache()}>
          <RefreshCw className="h-3.5 w-3.5" />
          Rescan
        </Button>
      </div>
    </div>
  );
}
