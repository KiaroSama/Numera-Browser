"use client";

import { AlertCircle, CheckCircle2, X } from "lucide-react";
import { useApp } from "@/lib/store";
import { cn } from "@/lib/utils";

export function Toaster() {
  const { toasts, dismissToast } = useApp();
  if (toasts.length === 0) {
    return null;
  }
  return (
    <div
      role="region"
      aria-live="polite"
      aria-label="Notifications"
      className="fixed bottom-4 right-4 z-[100] flex flex-col gap-2 max-w-[380px]"
    >
      {toasts.map((t) => (
        <div
          key={t.id}
          className={cn(
            "flex items-start gap-2.5 rounded-[6px] border px-3.5 py-2.5 text-[13px] shadow-[var(--menu-shadow)]",
            t.error ? "bg-card border-danger/50 text-ink" : "bg-card border-line text-ink",
          )}
        >
          {t.error ? (
            <AlertCircle className="h-4 w-4 text-danger shrink-0 mt-0.5" />
          ) : (
            <CheckCircle2 className="h-4 w-4 text-ok shrink-0 mt-0.5" />
          )}
          <span className="flex-1 leading-snug">{t.text}</span>
          {t.undo ? (
            <button
              type="button"
              onClick={() => {
                t.undo?.();
                dismissToast(t.id);
              }}
              className="text-[12px] font-medium text-accent-text hover:underline cursor-pointer shrink-0"
            >
              Undo
            </button>
          ) : null}
          <button
            type="button"
            aria-label="Dismiss notification"
            onClick={() => dismissToast(t.id)}
            className="text-ink-muted hover:text-ink cursor-pointer shrink-0"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      ))}
    </div>
  );
}
