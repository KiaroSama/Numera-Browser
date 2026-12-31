export class ApiError extends Error {
  status: number;
  kind: string;

  constructor(message: string, status: number, kind = "") {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.kind = kind;
  }
}

export interface BridgeConfig {
  endpoint: string;
  token: string;
}

export interface WindowActionResponse {
  ok: boolean;
  action?: string;
  maximized?: boolean;
}

const AUTH_STORAGE_KEY = "numera.token";
const TOKEN_RE = /^[A-Za-z0-9_-]{32,256}$/;
const ALLOWED_EXTERNAL_PREFIX = "https://github.com/KiaroSama/Numera-Browser";

export function getAuthToken(): string {
  try {
    return window.localStorage.getItem(AUTH_STORAGE_KEY) ?? "";
  } catch {
    return "";
  }
}

export function setAuthToken(token: string): void {
  try {
    const clean = token.trim();
    if (clean) {
      window.localStorage.setItem(AUTH_STORAGE_KEY, clean);
    } else {
      window.localStorage.removeItem(AUTH_STORAGE_KEY);
    }
  } catch {
    // storage unavailable
  }
}

/**
 * Validate the Tauri-injected `window.__NUMERA_UPDATES__` bridge contract
 * matching `dashboard/rust/updates.rs::bridge`.
 */
export function validateBridge(candidate: unknown): BridgeConfig | null {
  if (!candidate || typeof candidate !== "object") {
    return null;
  }
  const obj = candidate as { endpoint?: unknown; token?: unknown };
  const endpoint = typeof obj.endpoint === "string" ? obj.endpoint : "";
  const token = typeof obj.token === "string" ? obj.token : "";
  if (!endpoint || endpoint.length > 64 || !TOKEN_RE.test(token)) {
    return null;
  }
  try {
    const url = new URL(endpoint);
    if (
      url.protocol !== "http:" ||
      url.hostname !== "127.0.0.1" ||
      !url.port ||
      url.port === "0" ||
      url.pathname !== "/" ||
      url.username !== "" ||
      url.password !== "" ||
      url.search !== "" ||
      url.hash !== "" ||
      endpoint !== url.origin
    ) {
      return null;
    }
    return { endpoint: url.origin, token };
  } catch {
    return null;
  }
}

export function getDesktopBridge(): BridgeConfig | null {
  if (typeof window === "undefined") {
    return null;
  }
  return validateBridge(window.__NUMERA_UPDATES__);
}

export function onBridgeReady(cb: (bridge: BridgeConfig) => void): () => void {
  if (typeof window === "undefined") {
    return () => undefined;
  }
  const existing = getDesktopBridge();
  if (existing) {
    cb(existing);
  }
  const handler = () => {
    const bridge = getDesktopBridge();
    if (bridge) {
      cb(bridge);
    }
  };
  window.addEventListener("numera-updates-ready", handler);
  return () => window.removeEventListener("numera-updates-ready", handler);
}

export async function apiRequest<T>(
  method: string,
  path: string,
  body?: unknown,
  signal?: AbortSignal,
): Promise<T> {
  const headers: Record<string, string> = { Accept: "application/json" };
  const token = getAuthToken();
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }
  if (body !== undefined) {
    headers["Content-Type"] = "application/json";
  }

  let cache: RequestCache = "default";
  const isUpdateApply = method === "POST" && path === "/api/updates/apply";
  const isUpdatePrefs = method === "PUT" && path === "/api/updates/preferences";
  if (isUpdateApply || isUpdatePrefs) {
    const bridge = getDesktopBridge();
    if (bridge) {
      headers["X-Numera-Update-Approval"] = bridge.token;
    } else if (isUpdateApply) {
      throw new ApiError("Open the desktop app to authorize this update change.", 403, "BRIDGE");
    }
    cache = "no-store";
  }

  const resp = await fetch(path, {
    method,
    headers,
    body: body !== undefined ? JSON.stringify(body) : undefined,
    redirect: "error",
    cache,
    signal,
  });

  const text = await resp.text();
  let data: unknown = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = { detail: text };
    }
  }
  if (!resp.ok) {
    const obj = (data && typeof data === "object" ? data : {}) as {
      detail?: unknown;
      error?: unknown;
      failure_code?: unknown;
      code?: unknown;
    };
    const detail =
      (typeof obj.detail === "string" && obj.detail) ||
      (typeof obj.error === "string" && obj.error) ||
      (resp.status === 401
        ? "This engine requires an API token."
        : `Request failed (${resp.status}).`);
    const kind =
      (typeof obj.failure_code === "string" && obj.failure_code) ||
      (typeof obj.code === "string" && obj.code) ||
      "";
    throw new ApiError(detail, resp.status, kind);
  }
  return data as T;
}

export async function bridgeGet<T>(path: string): Promise<T | null> {
  const bridge = getDesktopBridge();
  if (!bridge) {
    return null;
  }
  try {
    const resp = await fetch(`${bridge.endpoint}${path}`, {
      method: "GET",
      headers: { "X-Numera-Update-Token": bridge.token },
      redirect: "error",
      credentials: "omit",
      cache: "no-store",
    });
    if (!resp.ok) {
      return null;
    }
    return (await resp.json()) as T;
  } catch {
    return null;
  }
}

export async function bridgePost<T>(path: string, body: unknown): Promise<T | null> {
  const bridge = getDesktopBridge();
  if (!bridge) {
    return null;
  }
  try {
    const resp = await fetch(`${bridge.endpoint}${path}`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-Numera-Update-Token": bridge.token,
      },
      body: JSON.stringify(body),
      redirect: "error",
      credentials: "omit",
      cache: "no-store",
    });
    if (!resp.ok) {
      return null;
    }
    const text = await resp.text();
    return text ? (JSON.parse(text) as T) : ({ ok: true } as T);
  } catch {
    return null;
  }
}

export async function windowAction(
  action: "minimize" | "toggle-maximize" | "close" | "start-dragging" | "ready",
): Promise<WindowActionResponse | null> {
  return bridgePost<WindowActionResponse>("/window", { action });
}

export async function syncShellTheme(theme: "light" | "dark"): Promise<boolean> {
  const res = await bridgePost<{ ok?: boolean }>("/theme", { theme });
  return res !== null;
}

export function isAllowedExternalUrl(raw: string): boolean {
  if (!raw.startsWith(ALLOWED_EXTERNAL_PREFIX)) {
    return false;
  }
  const rest = raw.slice(ALLOWED_EXTERNAL_PREFIX.length);
  return rest === "" || rest.startsWith("/") || rest.startsWith("#") || rest.startsWith("?");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isAllowedExternalUrl(url)) {
    throw new ApiError("Only Numera Browser GitHub links can open externally.", 400);
  }
  const res = await bridgePost<{ ok?: boolean }>("/open-external", { url });
  if (!res) {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

export async function copyViaBridge(text: string): Promise<boolean> {
  const res = await bridgePost<{ ok?: boolean }>("/clipboard", { text });
  return res !== null;
}
