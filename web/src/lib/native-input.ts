"use client";

import { useEffect, useRef } from "react";
import type { RefObject } from "react";

/**
 * React 19 tracks controlled input values via `_valueTracker`, so raw DOM writes
 * (`el.value = "x"; el.dispatchEvent(new Event("input" | "change", { bubbles: true }))`)
 * are ignored by synthetic `onChange`. Listen natively to stay in sync.
 */
export function useNativeInputSync<T extends HTMLInputElement | HTMLSelectElement>(
  ref: RefObject<T | null>,
  eventName: "input" | "change",
  onValue: (value: string) => void,
): void {
  const cbRef = useRef(onValue);
  useEffect(() => {
    cbRef.current = onValue;
  }, [onValue]);

  useEffect(() => {
    const el = ref.current;
    if (!el) {
      return;
    }
    const handler = () => {
      cbRef.current(el.value);
    };
    el.addEventListener(eventName, handler);
    return () => {
      el.removeEventListener(eventName, handler);
    };
  }, [ref, eventName]);
}

const SAFE_KEY_RE = /^[A-Za-z0-9_-]+$/;

/** Matches `dashboard/rust/model_app.rs::workflow_page_key`. */
export function workflowPageKey(workflowId: string, profileId: string): string {
  if (!SAFE_KEY_RE.test(workflowId) || !SAFE_KEY_RE.test(profileId)) {
    return "";
  }
  return `run_page_${workflowId.length}_${workflowId}_${profileId}`;
}
