import type { AuditReport, CoreCatalogs, CoreMetadata, ProfileRecord } from "./types";
import type { JsonValue } from "./api-types";

/**
 * Pure-TS fallback metadata used only in unit tests or before the Rust WASM
 * core finishes hydrating on first frame; once loaded, every catalog, audit,
 * coherence check, and fingerprint generator executes in Rust (`numera_core`).
 */
export interface CoreModule {
  core_metadata(): string;
  core_catalogs(): string;
  core_new_profile(folder: string, engine: string): string;
  core_demo_profiles(): string;
  core_audit_profile(profileJson: string): string;
  core_coherence(profileJson: string): string;
  core_regenerate_fingerprint(profileJson: string): string;
  core_apply_os_preset(profileJson: string, preset: string): string;
  core_change_os(profileJson: string, os: string): string;
  core_change_locale(profileJson: string, locale: string): string;
  core_format_accept_language(codesJson: string): string;
  core_webgl_renderers(vendor: string): string;
  core_profile_write(baseJson: string, draftJson: string): string;
  core_next_profile_name(profilesJson: string): string;
  core_format_bytes(n: number): string;
  core_os_hardware(os: string): string;
  core_build_batch(configJson: string, folder: string): string;
}

let cachedMod: CoreModule | null = null;
let cachedMeta: CoreMetadata | null = null;
let cachedCatalogs: CoreCatalogs | null = null;

export const FALLBACK_METADATA: CoreMetadata = {
  version: "0.10.0",
  os: ["Windows", "macOS", "Linux", "Android"],
  osPresets: [
    { id: "win10", label: "Windows 10", base: "Windows" },
    { id: "win11", label: "Windows 11", base: "Windows" },
    { id: "mac-intel", label: "Mac Intel", base: "macOS" },
    { id: "mac-arm", label: "Mac ARM (M1–M4)", base: "macOS" },
    { id: "linux", label: "Linux", base: "Linux" },
    { id: "android", label: "Android", base: "Android" },
  ],
  engines: [
    { id: "cloak", label: "CloakBrowser" },
    { id: "camoufox", label: "Camoufox" },
    { id: "patchright", label: "Patchright" },
    { id: "playwright", label: "Playwright" },
  ],
  proxyFormats: [
    "host:port",
    "host:port:user:pass",
    "user:pass@host:port",
    "http://host:port",
    "http://user:pass@host:port",
    "https://host:port",
    "socks5://host:port",
    "socks5://user:pass@host:port",
  ],
  locales: [
    { code: "en-US", timezone: "America/New_York" },
    { code: "en-GB", timezone: "Europe/London" },
    { code: "de-DE", timezone: "Europe/Berlin" },
    { code: "fr-FR", timezone: "Europe/Paris" },
    { code: "es-ES", timezone: "Europe/Madrid" },
    { code: "fa-IR", timezone: "Asia/Tehran" },
  ],
  countries: ["US", "GB", "PK", "IN", "DE", "FR", "ES", "TR", "IT", "BE"],
  versions: ["125.0.0.0", "126.0.0.0", "127.0.0.0", "128.0.0.0"],
  columnGroups: [
    {
      group: "Proxies",
      columns: [
        { id: "proxyType", label: "Proxy Type" },
        { id: "proxyPort", label: "Proxy Port" },
        { id: "proxyUser", label: "Proxy Username" },
      ],
    },
    {
      group: "Profile Notes",
      columns: [
        { id: "tags", label: "Tags" },
        { id: "folders", label: "Folders" },
      ],
    },
    {
      group: "Profile Info",
      columns: [
        { id: "os", label: "OS" },
        { id: "browserVersion", label: "Browser Version" },
        { id: "environment", label: "Environment" },
        { id: "engine", label: "Engine" },
        { id: "audit", label: "Audit" },
      ],
    },
    {
      group: "Date & Time",
      columns: [
        { id: "lastActive", label: "Last Active" },
        { id: "lastUpdate", label: "Last Update" },
        { id: "created", label: "Created" },
      ],
    },
  ],
  processorGens: ["M1", "M2", "M3", "M4", "M5"],
  updateStates: ["idle", "checking", "available", "current", "downloading", "ready", "error"],
};

export async function loadCore(): Promise<CoreModule | null> {
  if (cachedMod) {
    return cachedMod;
  }
  if (typeof window === "undefined") {
    return null;
  }
  try {
    const rawMod: object = await import("./pkg/numera_core.js");
    const mod = rawMod as CoreModule & { default?: () => Promise<void> };
    if (typeof mod.default === "function") {
      await mod.default();
    }
    cachedMod = mod;
    cachedMeta = JSON.parse(cachedMod.core_metadata()) as CoreMetadata;
    cachedCatalogs = JSON.parse(cachedMod.core_catalogs()) as CoreCatalogs;
    return cachedMod;
  } catch {
    return null;
  }
}

export function getMetadata(): CoreMetadata {
  return cachedMeta ?? FALLBACK_METADATA;
}

export function getCatalogs(): CoreCatalogs | null {
  return cachedCatalogs;
}

export function newProfile(folder: string, engine: string): ProfileRecord {
  if (cachedMod) {
    return JSON.parse(cachedMod.core_new_profile(folder, engine)) as ProfileRecord;
  }
  return {
    id: `local-${Date.now().toString(36)}`,
    name: "profile 1",
    folder,
    status: "stopped",
    os: "Windows",
    osPreset: "win11",
    tags: [],
    engine,
    browser: "Chrome",
    browserVersion: "158.0.0.0",
    userAgent:
      "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36",
    screen: "1920x1080",
    cores: 8,
    memory: 16,
    webglVendor: "Google Inc. (NVIDIA)",
    webglRenderer: "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0)",
    canvas: "Noise",
    webrtc: "Altered",
    audio: "Noise",
    fonts: "Masked",
    locale: "en-US",
    timezone: "America/New_York",
    geo: "Prompt",
    mediaVideo: 1,
    mediaAudio: 1,
    mediaSpeakers: 1,
    dnt: false,
    proxy: null,
    notes: "",
    startupUrls: "",
    extensions: "",
    ipBased: ["languages", "timezone", "geolocation"],
    clearOnStart: [],
    switchedOff: [],
    lastActive: "never",
  };
}

export function auditProfile(profile: ProfileRecord): AuditReport {
  if (cachedMod) {
    return JSON.parse(cachedMod.core_audit_profile(JSON.stringify(profile))) as AuditReport;
  }
  const issues: AuditReport["findings"] = [];
  if (profile.os === "Windows" && profile.webglRenderer.toLowerCase().includes("apple")) {
    issues.push({
      severity: "risk",
      message: "GPU renderer does not match Windows.",
      suggestion: "Select a Windows Direct3D GPU or regenerate fingerprint.",
    });
  }
  const score = Math.max(0, 100 - issues.length * 45);
  return {
    grade: score >= 80 ? "good" : score >= 60 ? "warn" : "risk",
    score,
    findings: issues,
  };
}

export function coherenceIssues(profile: ProfileRecord): Array<string> {
  if (cachedMod) {
    return JSON.parse(cachedMod.core_coherence(JSON.stringify(profile))) as Array<string>;
  }
  return [];
}

export function regenerateFingerprint(profile: ProfileRecord): ProfileRecord {
  if (cachedMod) {
    return JSON.parse(
      cachedMod.core_regenerate_fingerprint(JSON.stringify(profile)),
    ) as ProfileRecord;
  }
  return { ...profile };
}

export function applyOsPreset(profile: ProfileRecord, preset: string): ProfileRecord {
  if (cachedMod) {
    return JSON.parse(
      cachedMod.core_apply_os_preset(JSON.stringify(profile), preset),
    ) as ProfileRecord;
  }
  return { ...profile, osPreset: preset };
}

export function changeLocale(profile: ProfileRecord, locale: string): ProfileRecord {
  if (cachedMod) {
    return JSON.parse(
      cachedMod.core_change_locale(JSON.stringify(profile), locale),
    ) as ProfileRecord;
  }
  return { ...profile, locale };
}

export function formatAcceptLanguage(codes: Array<string>): string {
  if (cachedMod) {
    return cachedMod.core_format_accept_language(JSON.stringify(codes));
  }
  if (codes.length === 0) {
    return "en-US,en;q=0.9";
  }
  return codes.map((c, idx) => (idx === 0 ? c : `${c};q=0.${Math.max(1, 10 - idx)}`)).join(",");
}

export function webglRenderers(vendor: string): Array<string> {
  if (cachedMod) {
    return JSON.parse(cachedMod.core_webgl_renderers(vendor)) as Array<string>;
  }
  return [];
}

export function profileWriteDiff(
  base: ProfileRecord,
  draft: ProfileRecord,
): Partial<ProfileRecord> {
  if (cachedMod) {
    return JSON.parse(
      cachedMod.core_profile_write(JSON.stringify(base), JSON.stringify(draft)),
    ) as Partial<ProfileRecord>;
  }
  return draft;
}

export function buildBatchProfiles(config: JsonValue, folder: string): Array<ProfileRecord> {
  if (cachedMod) {
    return JSON.parse(
      cachedMod.core_build_batch(JSON.stringify(config), folder),
    ) as Array<ProfileRecord>;
  }
  return [];
}

export function formatBytes(n: number): string {
  if (cachedMod) {
    return cachedMod.core_format_bytes(n);
  }
  if (n >= 1_073_741_824) {
    return `${(n / 1_073_741_824).toFixed(1)} GiB`;
  }
  if (n >= 1_048_576) {
    return `${(n / 1_048_576).toFixed(1)} MiB`;
  }
  return `${Math.ceil(n / 1024)} KiB`;
}

export function engineLabel(engine: string | null | undefined): string {
  const key = engine ?? "";
  const hit = getMetadata().engines.find((e) => e.id === key);
  return hit ? hit.label : key || "Playwright";
}
