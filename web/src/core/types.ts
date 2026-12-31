export type ViewId =
  | "profiles"
  | "proxies"
  | "extensions"
  | "engines"
  | "automation"
  | "workflows"
  | "folders"
  | "health"
  | "settings"
  | "help";

export type SettingsTabId =
  | "overview"
  | "default-profile"
  | "updates"
  | "api"
  | "storage"
  | "about";

export type ThemePref = "system" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

export interface ProxyRecord {
  id?: string;
  type: string;
  host: string;
  port: string | number;
  user?: string | null;
  pass?: string | null;
  country?: string | null;
  label?: string | null;
  rotateUrl?: string | null;
  archived?: boolean;
  profiles?: number;
  status?: string;
  lastCheck?: {
    ip?: string;
    country?: string | null;
    latencyMs?: number;
    error?: string;
  } | null;
}

export interface ProfileRecord {
  id: string;
  name: string;
  folder: string;
  status: string;
  os: string;
  osPreset?: string;
  tags: Array<string>;
  engine: string | null;
  browser: string;
  browserVersion: string;
  userAgent: string;
  screen: string;
  cores: number;
  memory: number;
  webglVendor: string;
  webglRenderer: string;
  canvas: string;
  webrtc: string;
  audio: string;
  fonts: string;
  fontList?: string;
  locale: string;
  acceptLanguage?: string;
  timezone: string;
  geo: string;
  geoLat?: string;
  geoLon?: string;
  geoAccuracy?: number;
  mediaVideo: number;
  mediaAudio: number;
  mediaSpeakers?: number;
  mediaDevices?: string;
  clientRects?: string;
  webglImage?: string;
  dnt: boolean;
  proxy: ProxyRecord | null;
  notes: string;
  startupUrls: string;
  startUrlMode?: string;
  extensions: string;
  bookmarks?: string;
  launchArgs?: string;
  dns?: string;
  ipBased?: Array<string>;
  clearOnStart?: Array<string>;
  switchedOff?: Array<string>;
  lastActive: string;
  createdAt?: string;
  updatedAt?: string;
  pinned?: boolean;
  _new?: boolean;
  _rev?: string | number | null;
}

export interface AuditFinding {
  severity: "ok" | "warn" | "risk";
  message: string;
  suggestion?: string;
}

export interface AuditReport {
  grade: "good" | "warn" | "risk";
  score: number;
  findings: Array<AuditFinding>;
}

export interface AppConfig {
  root?: string;
  version?: string;
  folders?: Array<string>;
  default_engine?: string;
  default_extensions?: Array<string>;
  default_profile?: DefaultProfileSettings;
  proxyCount?: number;
}

export interface TokenRecord {
  id: string;
  name: string;
  created: number;
  lastUsed?: number | null;
}

export interface TokensResponse {
  tokens: Array<TokenRecord>;
  envToken: boolean;
}

export interface ExtensionRecord {
  path: string;
  name?: string;
  icon?: string | null;
}

export interface TrashRecord {
  profile_id: string;
  name: string;
  deleted_at: string;
  has_vault_secret?: boolean;
}

export interface CacheCategory {
  id: string;
  label: string;
  bytes: number;
  item_count: number;
}

export interface CacheInventory {
  total_reclaimable_bytes: number;
  formatted_size: string;
  categories: Array<CacheCategory>;
}

export interface LanguageEntry {
  code: string;
  label: string;
}

export interface TimezoneEntry {
  id: string;
  offset: string;
}

export interface ColumnGroup {
  group: string;
  columns: Array<{ id: string; label: string }>;
}

export interface CoreMetadata {
  version: string;
  os: Array<string>;
  osPresets: Array<{ id: string; label: string; base: string }>;
  engines: Array<{ id: string; label: string }>;
  proxyFormats: Array<string>;
  locales: Array<{ code: string; timezone: string }>;
  countries: Array<string>;
  versions: Array<string>;
  columnGroups: Array<ColumnGroup>;
  processorGens: Array<string>;
  updateStates: Array<string>;
}

export interface CoreCatalogs {
  languages: Array<LanguageEntry>;
  timezones: Array<TimezoneEntry>;
  fonts: Array<string>;
  webgl: Record<string, Array<string>>;
  presets: {
    browserVersions: Array<string>;
    desktopResolutions: Array<string>;
    androidResolutions: Array<string>;
    cpuThreads: Array<number>;
    ramOptions: Array<number>;
    geoAccuracySteps: Array<number>;
    startUrlModes: Array<string>;
    defaultBookmarks: Array<string>;
    columns: Array<string>;
  };
}

export interface ScraplingToolInfo {
  name: string;
  group?: string;
  description?: string;
  defaultArgs?: string;
}

export interface DefaultProfileSettings {
  osPreset: string;
  browserVersion: string;
  screen: string;
  minScreen: string;
  maxScreen: string;
  nameTemplate: string;
  language: string;
  startUrlMode: string;
  proxyMode: "none" | "custom";
  dns: string;
  launchArgs: string;
  bookmarks: string;
  disableImages: boolean;
  disableVideoAutoplay: boolean;
}

export interface ToastItem {
  id: number;
  text: string;
  error: boolean;
  undo?: () => void;
}
