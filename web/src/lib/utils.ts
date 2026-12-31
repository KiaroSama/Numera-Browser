import { clsx } from "clsx";
import type { ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";
import { copyViaBridge } from "@/api/client";

export function cn(...inputs: Array<ClassValue>): string {
  return twMerge(clsx(inputs));
}

export function errorMessage(error: unknown, fallback: string): string {
  return error instanceof Error ? error.message : fallback;
}

const AVATAR_PALETTE = [
  "#6d5ce8",
  "#4c6ef5",
  "#0ca678",
  "#e67700",
  "#d6336c",
  "#7950f2",
  "#0b7285",
  "#5c940d",
];

/** Deterministic vibrant avatar color per profile id so avatars stay stable across renders. */
export function avatarColor(seed: string): string {
  let h = 2_166_136_261;
  for (let i = 0; i < seed.length; i++) {
    h ^= seed.charCodeAt(i);
    h = Math.imul(h, 16_777_619);
  }
  return AVATAR_PALETTE[Math.abs(h) % AVATAR_PALETTE.length] ?? "#6d5ce8";
}

export function avatarInitials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  const first = parts[0];
  const second = parts[1];
  if (!first) {
    return "NB";
  }
  if (!second) {
    return first.slice(0, 2).toUpperCase();
  }
  return `${first[0] ?? ""}${second[0] ?? ""}`.toUpperCase();
}

export function formatRelativeTime(value: string | number | null | undefined): string {
  if (!value || value === "never") {
    return "Never";
  }
  const ts = typeof value === "number" ? (value < 1e12 ? value * 1000 : value) : Date.parse(value);
  if (Number.isNaN(ts)) {
    return String(value);
  }
  const diffSec = Math.round((Date.now() - ts) / 1000);
  if (diffSec < 45) {
    return "Just now";
  }
  if (diffSec < 3600) {
    return `${Math.floor(diffSec / 60)}m ago`;
  }
  if (diffSec < 86_400) {
    return `${Math.floor(diffSec / 3600)}h ago`;
  }
  if (diffSec < 2_592_000) {
    return `${Math.floor(diffSec / 86_400)}d ago`;
  }
  return new Date(ts).toISOString().slice(0, 10);
}

export function parseProxySummary(
  proxy: { type?: string; host?: string; port?: string | number; country?: string | null } | null,
): string {
  if (!proxy || !proxy.host) {
    return "No proxy";
  }
  const port = proxy.port ? `:${proxy.port}` : "";
  return `${proxy.host}${port}`;
}

export function countryFlag(code: string | null | undefined): string {
  if (!code || code.length !== 2) {
    return "";
  }
  const upper = code.toUpperCase();
  const base = 0x1_f1_e6;
  const a = upper.charCodeAt(0) - 65;
  const b = upper.charCodeAt(1) - 65;
  if (a < 0 || a > 25 || b < 0 || b > 25) {
    return "";
  }
  return String.fromCodePoint(base + a, base + b);
}

/** Prefer native Clipboard API, then Tauri `/clipboard` bridge, then execCommand fallback. */
export async function copyToClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fallback below handles unfocused WebView2 / loopback HTTP contexts cleanly
  }
  if (await copyViaBridge(text)) {
    return true;
  }
  try {
    const el = document.createElement("textarea");
    el.value = text;
    el.setAttribute("readonly", "");
    el.style.position = "fixed";
    el.style.opacity = "0";
    document.body.append(el);
    el.select();
    const ok = document.execCommand("copy");
    el.remove();
    return ok;
  } catch {
    return false;
  }
}

export function safeExternalUrl(raw: string): string | null {
  try {
    const u = new URL(raw);
    return u.protocol === "https:" || u.protocol === "http:" ? u.href : null;
  } catch {
    return null;
  }
}

export function sanitizeCookieDomains(
  cookiesRaw: unknown,
): Array<{ domain: string; count: number }> {
  if (!Array.isArray(cookiesRaw)) {
    return [];
  }
  const counts = new Map<string, number>();
  for (const item of cookiesRaw) {
    if (!item || typeof item !== "object") {
      continue;
    }
    const raw = (item as { domain?: unknown }).domain;
    if (typeof raw !== "string" || !raw.trim()) {
      continue;
    }
    const clean = raw.replace(/^\./, "").trim();
    counts.set(clean, (counts.get(clean) ?? 0) + 1);
  }
  return Array.from(counts.entries())
    .map(([domain, count]) => ({ domain, count }))
    .sort((a, b) => b.count - a.count)
    .slice(0, 6);
}
