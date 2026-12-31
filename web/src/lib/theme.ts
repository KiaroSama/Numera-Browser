"use client";

import { useCallback, useEffect, useState } from "react";
import { onBridgeReady, syncShellTheme } from "@/api/client";
import type { ResolvedTheme, ThemePref } from "@/core/types";

const PREF_KEY = "numera.themePref";

export function resolveTheme(pref: ThemePref): ResolvedTheme {
  if (pref === "light" || pref === "dark") {
    return pref;
  }
  if (typeof window !== "undefined" && window.matchMedia) {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return "dark";
}

function readInitialPref(): ThemePref {
  if (typeof window === "undefined") {
    return "dark";
  }
  try {
    const saved = window.localStorage.getItem(PREF_KEY);
    if (saved === "light" || saved === "dark" || saved === "system") {
      return saved;
    }
  } catch {
    return "dark";
  }
  return "system";
}

function applyThemeDom(theme: ResolvedTheme): void {
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.style.backgroundColor = theme === "light" ? "#f9f9fa" : "#191a23";
}

interface ViewTransitionDoc {
  startViewTransition?: (cb: () => void) => { finished: Promise<void> };
}

/**
 * Manages Light / Dark / System theme with a directional edge-reveal
 * ViewTransition sweep (LTR toward light, RTL toward dark) and keeps the
 * native Tauri window chrome synchronized via `/theme` (incl. on bridge ready).
 */
export function useTheme(): {
  pref: ThemePref;
  resolved: ResolvedTheme;
  setPref: (next: ThemePref) => void;
  toggle: () => void;
} {
  const [pref, setPrefState] = useState<ThemePref>("dark");
  const [resolved, setResolved] = useState<ResolvedTheme>("dark");

  useEffect(() => {
    const initial = readInitialPref();
    const r = resolveTheme(initial);
    // Synchronize external DOM/theme preference once on mount.
    const raf = window.requestAnimationFrame(() => {
      setPrefState(initial);
      setResolved(r);
      applyThemeDom(r);
      void syncShellTheme(r);
    });
    const unsub = onBridgeReady(() => {
      void syncShellTheme(resolveTheme(readInitialPref()));
    });
    return () => {
      window.cancelAnimationFrame(raf);
      unsub();
    };
  }, []);

  useEffect(() => {
    if (pref !== "system" || !window.matchMedia) {
      return;
    }
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => {
      const r = mq.matches ? "dark" : "light";
      setResolved(r);
      applyThemeDom(r);
      void syncShellTheme(r);
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [pref]);

  const setPref = useCallback(
    (next: ThemePref) => {
      try {
        window.localStorage.setItem(PREF_KEY, next);
      } catch {
        // storage unavailable
      }
      const nextResolved = resolveTheme(next);
      const changed = nextResolved !== resolved;
      setPrefState(next);
      setResolved(nextResolved);

      const reduceMotion =
        typeof window !== "undefined" &&
        window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
      const doc = document as ViewTransitionDoc;

      if (changed && !reduceMotion && typeof doc.startViewTransition === "function") {
        const dir = nextResolved === "light" ? "ltr" : "rtl";
        document.documentElement.dataset.themeSweep = dir;
        const vt = doc.startViewTransition(() => applyThemeDom(nextResolved));
        void vt.finished.finally(() => {
          delete document.documentElement.dataset.themeSweep;
        });
      } else {
        applyThemeDom(nextResolved);
      }
      void syncShellTheme(nextResolved);
    },
    [resolved],
  );

  const toggle = useCallback(() => {
    setPref(resolved === "dark" ? "light" : "dark");
  }, [resolved, setPref]);

  return { pref, resolved, setPref, toggle };
}
