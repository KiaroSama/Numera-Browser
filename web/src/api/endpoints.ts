import { apiRequest } from "@/api/client";
import type {
  AttachResponse,
  CacheCleanResponse,
  CloakOfferResponse,
  CollisionsResponse,
  CookiesResponse,
  EnginesMap,
  HealthResponse,
  IpCheckResponse,
  JsonValue,
  OkResponse,
  OwnedPagesResponse,
  ProxyBatchTestResponse,
  ProxyRotateResponse,
  ProxyTestResponse,
  ScheduleRecord,
  ScraplingExtractResponse,
  ScraplingStatusResponse,
  ScraplingToolResult,
  UpdateCheckReport,
  UpdatePreferences,
  WorkflowExportResponse,
  WorkflowRecord,
  WorkflowResultsResponse,
  WorkflowRunRecord,
} from "@/core/api-types";
import type {
  AppConfig,
  CacheInventory,
  ExtensionRecord,
  ProfileRecord,
  ProxyRecord,
  ScraplingToolInfo,
  TokensResponse,
  TrashRecord,
} from "@/core/types";

/**
 * Every path in this module maps 1:1 to a real route in `engine-rust/src/http`.
 * Verified by `endpoints.contract.test.ts` against `engine-routes.json`.
 */
export const api = {
  // System & auth
  getHealth: () => apiRequest<HealthResponse>("GET", "/api/health"),
  getReady: () => apiRequest<string>("GET", "/api/ready"),
  getConfig: () => apiRequest<AppConfig>("GET", "/api/config"),
  saveConfig: (patch: Partial<AppConfig>) => apiRequest<AppConfig>("PUT", "/api/config", patch),
  getTokens: () => apiRequest<TokensResponse>("GET", "/api/tokens"),
  createToken: (name: string) =>
    apiRequest<{ id: string; name: string; token: string }>("POST", "/api/tokens", { name }),
  revokeToken: (id: string) =>
    apiRequest<OkResponse>("DELETE", `/api/tokens/${encodeURIComponent(id)}`),
  search: (query: string) =>
    apiRequest<JsonValue>("GET", `/api/search?q=${encodeURIComponent(query)}`),
  getCatalog: () => apiRequest<JsonValue>("GET", "/api/catalog"),
  getCatalogSection: (section: string) =>
    apiRequest<JsonValue>("GET", `/api/catalog/${encodeURIComponent(section)}`),
  validateFingerprint: (profile: Partial<ProfileRecord>) =>
    apiRequest<OkResponse>("POST", "/api/fingerprint/validate", profile),

  // Profiles
  listProfiles: () => apiRequest<Array<ProfileRecord>>("GET", "/api/profiles"),
  createProfile: (draft: Partial<ProfileRecord>) =>
    apiRequest<ProfileRecord>("POST", "/api/profiles", draft),
  updateProfile: (id: string, patch: Partial<ProfileRecord>) =>
    apiRequest<ProfileRecord>("PUT", `/api/profiles/${encodeURIComponent(id)}`, patch),
  deleteProfile: (id: string, permanent = false) =>
    apiRequest<OkResponse>(
      "DELETE",
      `/api/profiles/${encodeURIComponent(id)}?permanent=${permanent ? "true" : "false"}`,
    ),
  deleteProfilesBulk: (ids: Array<string>, permanent = false) =>
    apiRequest<OkResponse>("POST", "/api/profiles/delete", { ids, permanent }),
  batchCreateProfiles: (profiles: Array<Partial<ProfileRecord>>) =>
    apiRequest<Array<ProfileRecord>>("POST", "/api/profiles/batch", { profiles }),
  bulkUpdateProfiles: (ids: Array<string>, patch: Partial<ProfileRecord>) =>
    apiRequest<Array<ProfileRecord>>("POST", "/api/profiles/bulk", { ids, patch }),
  importProfiles: (payload: JsonValue) =>
    apiRequest<OkResponse>("POST", "/api/profiles/import", payload),
  getProfilesHealth: () => apiRequest<JsonValue>("GET", "/api/profiles/health"),
  getProfileCollisions: () => apiRequest<CollisionsResponse>("GET", "/api/profiles/collisions"),
  launchProfile: (id: string) =>
    apiRequest<OkResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/launch`, {}),
  stopProfile: (id: string) =>
    apiRequest<OkResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/stop`, {}),
  attachProfile: (id: string, headless = false) =>
    apiRequest<AttachResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/attach`, {
      headless,
    }),
  warmupProfile: (id: string, minutes = 5, preset = "default") =>
    apiRequest<OkResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/warmup`, {
      minutes,
      preset,
    }),
  alignProfile: (id: string) =>
    apiRequest<JsonValue>("POST", `/api/profiles/${encodeURIComponent(id)}/align`),
  trustProfile: (id: string) =>
    apiRequest<JsonValue>("POST", `/api/profiles/${encodeURIComponent(id)}/trust`),
  probeTls: (id: string) =>
    apiRequest<JsonValue>("POST", `/api/profiles/${encodeURIComponent(id)}/tls`),
  probeDns: (id: string) =>
    apiRequest<JsonValue>("POST", `/api/profiles/${encodeURIComponent(id)}/dns`),
  testProfileProxy: (id: string) =>
    apiRequest<ProxyTestResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/proxy-test`),
  auditProfileRemote: (id: string) =>
    apiRequest<JsonValue>("POST", `/api/profiles/${encodeURIComponent(id)}/audit`),
  checkProfileIp: (id: string) =>
    apiRequest<IpCheckResponse>("GET", `/api/profiles/${encodeURIComponent(id)}/ip-check`),
  getProfileCapabilities: (id: string) =>
    apiRequest<JsonValue>("GET", `/api/profiles/${encodeURIComponent(id)}/capabilities`),
  getEffectiveIdentity: (id: string) =>
    apiRequest<JsonValue>("GET", `/api/profiles/${encodeURIComponent(id)}/effective-identity`),
  regenerateIdentity: (id: string) =>
    apiRequest<JsonValue>(
      "POST",
      `/api/profiles/${encodeURIComponent(id)}/effective-identity/regenerate`,
      {},
    ),
  listProfilePages: (id: string) =>
    apiRequest<OwnedPagesResponse>("GET", `/api/profiles/${encodeURIComponent(id)}/pages`),
  getProfileCookies: (id: string) =>
    apiRequest<CookiesResponse | Array<{ domain?: string }>>(
      "GET",
      `/api/profiles/${encodeURIComponent(id)}/cookies`,
    ),
  importProfileCookies: (id: string, body: { cookies: JsonValue; replace?: boolean }) =>
    apiRequest<OkResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/cookies`, body),
  exportProfileCookies: (id: string, format: "json" | "netscape" = "json") =>
    apiRequest<{ profile_id: string; format: string; count: number; content: string }>(
      "GET",
      `/api/profiles/${encodeURIComponent(id)}/cookies/export?format=${format}`,
    ),

  // Fleet
  fleetStart: (body: { profile_ids: Array<string> }) =>
    apiRequest<OkResponse>("POST", "/api/fleet/start", body),
  fleetStop: (body: { profile_ids: Array<string> }) =>
    apiRequest<OkResponse>("POST", "/api/fleet/stop", body),
  fleetSync: (profileIds: Array<string>, action: string, url: string | null = null) =>
    apiRequest<OkResponse>("POST", "/api/fleet/sync", {
      profile_ids: profileIds,
      action,
      url,
    }),

  // Trash / Restore
  listTrash: () =>
    apiRequest<Array<TrashRecord> | { profiles?: Array<TrashRecord> }>(
      "GET",
      "/api/profiles/trash",
    ),
  restoreTrash: (id: string) =>
    apiRequest<OkResponse>("POST", `/api/profiles/${encodeURIComponent(id)}/restore`, {}),
  purgeTrash: (id: string) =>
    apiRequest<OkResponse>("DELETE", `/api/profiles/trash/${encodeURIComponent(id)}`),
  emptyTrash: () => apiRequest<OkResponse>("POST", "/api/profiles/trash/empty", {}),

  // Folders
  createFolder: (name: string) => apiRequest<AppConfig>("POST", "/api/folders", { name }),
  renameFolder: (from: string, to: string) =>
    apiRequest<AppConfig>("POST", "/api/folders/rename", { from, to }),
  deleteFolder: (name: string) => apiRequest<AppConfig>("POST", "/api/folders/delete", { name }),

  // Proxies
  listProxies: () => apiRequest<Array<ProxyRecord>>("GET", "/api/proxies"),
  addProxiesText: (text: string) =>
    apiRequest<{ added: number; total: number }>("POST", "/api/proxies", { text }),
  updateProxy: (id: string, patch: Partial<ProxyRecord>) =>
    apiRequest<ProxyRecord>("PUT", `/api/proxies/${encodeURIComponent(id)}`, patch),
  deleteProxy: (id: string) =>
    apiRequest<OkResponse>("DELETE", `/api/proxies/${encodeURIComponent(id)}`),
  deleteProxies: (ids: Array<string>) =>
    apiRequest<OkResponse>("POST", "/api/proxies/delete", { ids }),
  testProxy: (id: string) =>
    apiRequest<ProxyTestResponse>("POST", `/api/proxies/${encodeURIComponent(id)}/test`),
  testProxies: (ids: Array<string>) =>
    apiRequest<ProxyBatchTestResponse>("POST", "/api/proxies/test", { ids }),
  rotateProxy: (id: string) =>
    apiRequest<ProxyRotateResponse>("POST", `/api/proxies/${encodeURIComponent(id)}/rotate`),
  rotateProxies: (ids: Array<string>) =>
    apiRequest<ProxyRotateResponse>("POST", "/api/proxies/rotate", { ids }),
  archiveProxies: (ids: Array<string>, archived: boolean) =>
    apiRequest<OkResponse>("POST", "/api/proxies/archive", { ids, archived }),
  exportProxies: (ids: Array<string>) =>
    apiRequest<{ count: number; text: string }>("POST", "/api/proxies/export", { ids }),
  assignProxies: async (options?: { proxyIds: Array<string>; profileIds: Array<string> }) => {
    if (options && (options.proxyIds.length === 0 || options.profileIds.length === 0)) {
      throw new Error("Explicit proxy assignment needs at least one proxy and profile.");
    }
    return apiRequest<OkResponse>("POST", "/api/proxies/assign", options ?? {});
  },

  // Extensions
  listExtensions: () =>
    apiRequest<
      | { extensions?: Array<ExtensionRecord>; items?: Array<ExtensionRecord> }
      | Array<ExtensionRecord>
    >("GET", "/api/extensions/installed"),
  installExtension: (url: string) =>
    apiRequest<{ name: string; reused?: boolean; default_extensions: Array<string> }>(
      "POST",
      "/api/extensions/install",
      { url },
    ),

  // Engines & Scrapling (17 tools)
  getEngines: () => apiRequest<{ engines?: EnginesMap } | EnginesMap>("GET", "/api/engines"),
  getCloakAcquisition: () =>
    apiRequest<CloakOfferResponse>("GET", "/api/engines/cloak/acquisition"),
  runCloakAcquisition: (body: { offer_id: string; consent: boolean; expected_version: string }) =>
    apiRequest<OkResponse>("POST", "/api/engines/cloak/acquisition", body),
  getScraplingStatus: () =>
    apiRequest<ScraplingStatusResponse>("GET", "/api/integrations/scrapling/status"),
  listScraplingTools: () =>
    apiRequest<{ tools?: Array<ScraplingToolInfo> } | Array<ScraplingToolInfo>>(
      "GET",
      "/api/scrapling/tools",
    ),
  runScraplingTool: (name: string, args: JsonValue) =>
    apiRequest<ScraplingToolResult>(
      "POST",
      `/api/scrapling/tools/${encodeURIComponent(name)}`,
      args,
    ),
  extractScrapling: (body: JsonValue) =>
    apiRequest<ScraplingExtractResponse>("POST", "/api/integrations/scrapling/extract", body),
  cancelScraplingExtraction: (jobId: string) =>
    apiRequest<OkResponse>(
      "POST",
      `/api/integrations/scrapling/extractions/${encodeURIComponent(jobId)}/cancel`,
      {},
    ),
  checkScraplingUpdates: () =>
    apiRequest<OkResponse>("POST", "/api/integrations/scrapling/updates/check", {}),
  applyScraplingUpdates: (body: JsonValue) =>
    apiRequest<OkResponse>("POST", "/api/integrations/scrapling/updates/apply", body),
  saveScraplingUpdateConfig: (body: JsonValue) =>
    apiRequest<OkResponse>("PUT", "/api/integrations/scrapling/updates/config", body),

  // Schedules & Workflows
  listSchedules: () => apiRequest<Array<ScheduleRecord>>("GET", "/api/schedules"),
  createSchedule: (body: Omit<ScheduleRecord, "id">) =>
    apiRequest<ScheduleRecord>("POST", "/api/schedules", body),
  updateSchedule: (id: string, body: Partial<ScheduleRecord>) =>
    apiRequest<ScheduleRecord>("PUT", `/api/schedules/${encodeURIComponent(id)}`, body),
  deleteSchedule: (id: string) =>
    apiRequest<OkResponse>("DELETE", `/api/schedules/${encodeURIComponent(id)}`),
  listWorkflows: () =>
    apiRequest<{ workflows?: Array<WorkflowRecord> } | Array<WorkflowRecord>>(
      "GET",
      "/api/workflows",
    ),
  saveWorkflow: (body: Partial<WorkflowRecord>) =>
    apiRequest<WorkflowRecord>("POST", "/api/workflows", body),
  deleteWorkflow: (id: string) =>
    apiRequest<OkResponse>("DELETE", `/api/workflows/${encodeURIComponent(id)}`),
  runWorkflow: (id: string, body: JsonValue = {}) =>
    apiRequest<WorkflowRunRecord>("POST", `/api/workflows/${encodeURIComponent(id)}/run`, body),
  listWorkflowRuns: () =>
    apiRequest<{ runs?: Array<WorkflowRunRecord> } | Array<WorkflowRunRecord>>(
      "GET",
      "/api/workflows/runs",
    ),
  cancelWorkflowRun: (runId: string) =>
    apiRequest<OkResponse>("POST", `/api/workflows/runs/${encodeURIComponent(runId)}/cancel`, {}),
  getWorkflowRunResults: (runId: string) =>
    apiRequest<WorkflowResultsResponse>(
      "GET",
      `/api/workflows/runs/${encodeURIComponent(runId)}/results`,
    ),
  exportWorkflowRun: (runId: string, body: JsonValue = {}) =>
    apiRequest<WorkflowExportResponse>(
      "POST",
      `/api/workflows/runs/${encodeURIComponent(runId)}/export`,
      body,
    ),

  // Storage & Cache Cleaner
  getCacheInventory: () => apiRequest<CacheInventory>("GET", "/api/storage/caches"),
  cleanCache: (categories: Array<string> = []) =>
    apiRequest<CacheCleanResponse>(
      "POST",
      "/api/storage/caches/clean",
      categories.length > 0 ? { categories } : {},
    ),

  // Updates
  checkUpdates: (channel: "all" | "app" | "browsers" = "all") =>
    apiRequest<UpdateCheckReport>("GET", `/api/updates/check?channel=${channel}`),
  getUpdatePreferences: () => apiRequest<UpdatePreferences>("GET", "/api/updates/preferences"),
  saveUpdatePreferences: (prefs: UpdatePreferences) =>
    apiRequest<UpdatePreferences>("PUT", "/api/updates/preferences", prefs),
  applyUpdates: (body: {
    channel: "all" | "app" | "browsers";
    clean_old: boolean;
    offerId: string;
  }) => apiRequest<OkResponse>("POST", "/api/updates/apply", body),
};
