/**
 * Concrete JSON boundary types derived from `engine-rust/src/http` and
 * `dashboard/rust/contracts.rs` so `endpoints.ts` and views avoid loose
 * `Record<string, unknown>` dictionaries.
 */
export type JsonValue =
  | string
  | number
  | boolean
  | null
  | Array<JsonValue>
  | { readonly [key: string]: JsonValue };

export interface HealthResponse {
  ok?: boolean;
  version?: string;
  status?: string;
}

export interface OkResponse {
  ok?: boolean;
  removed?: number;
  missing?: Array<string>;
  failed?: Array<string>;
  trashed?: boolean;
  detail?: string;
}

export type FleetAction = "launch" | "stop" | "navigate";

export interface FleetResponse {
  action: FleetAction;
  outcome: "succeeded" | "partial" | "failed" | "cancelled" | "outcome_unknown";
  exit_code: number;
  summary: { total: number; succeeded: number; failed: number; unknown: number };
  results: Array<{ profile_id: string; ok: boolean; error: string | null }>;
}

export interface EnginesMap {
  [engineId: string]:
    | {
        installed?: boolean;
        available?: boolean;
        ready?: boolean;
        version?: string;
        path?: string;
      }
    | undefined;
}

export interface CloakOfferResponse {
  engine?: string;
  available?: boolean;
  installed?: boolean;
  offer_id?: string;
  version?: string;
  reason?: string | null;
}

export interface ScraplingStatusResponse {
  health?: string;
  state?: string;
  ready?: boolean;
  installed?: boolean;
  installed_version?: string;
  active_version?: string;
  latest_upstream?: string;
  latest_upstream_version?: string;
  known_good_version?: string;
  compatibility_reason?: string;
  auto_update?: boolean;
  progress?: string | null;
  capabilities?: {
    cdp_attach_engines?: Array<string>;
    cdp_attach_runtime_ready?: boolean;
  };
}

export interface OwnedPageRecord {
  page_ref: string;
  origin: string;
  title?: string;
  profile_id?: string;
  session_generation?: number;
}

export interface OwnedPagesResponse {
  profile_id?: string;
  session_generation?: number;
  pages?: Array<OwnedPageRecord>;
}

export interface ScraplingExtractResponse {
  job_id?: string;
  status?: string;
  page_ref?: string;
  runtime_version?: string;
  runtime_generation?: string;
  rows?: Array<JsonValue>;
  links?: Array<JsonValue>;
  truncated?: boolean;
  warnings?: Array<JsonValue>;
  failure_code?: string;
}

export interface ScraplingToolResult {
  ok?: boolean;
  result?: JsonValue;
  error?: string;
  [key: string]: JsonValue | undefined;
}

export interface ScheduleRecord {
  id: string;
  profileId?: string;
  everyHours?: number;
  minutes?: number;
  preset?: string;
  enabled?: boolean;
}

export interface WorkflowStepResult {
  step?: number;
  status?: string;
  outcome?: string;
  matches?: number;
  truncated?: boolean;
  failure_code?: string;
}

export interface WorkflowProfileResult {
  profile_id?: string;
  outcome?: string;
  failure_code?: string;
  steps?: Array<WorkflowStepResult>;
}

export interface WorkflowRecord {
  id: string;
  name?: string;
  mode?: string;
  retain_results?: boolean;
  profile_ids?: Array<string>;
  origins?: Array<string>;
  revision?: number;
  steps?: Array<JsonValue>;
}

export interface WorkflowRunRecord {
  id?: string;
  run_id?: string;
  workflow_id?: string;
  status?: string;
  outcome?: string | null;
  cancelled?: boolean;
  retain_results?: boolean;
  result_ref?: string | null;
  result_expires_at?: number | null;
  failure_code?: string;
  per_profile_results?: Array<WorkflowProfileResult>;
  started_at?: string;
}

export interface WorkflowArtifactEntry {
  page_ref?: string;
  runtime_version?: string;
  runtime_generation?: string;
  workflow_revision?: number;
  failure_code?: string;
  result?: {
    page_ref?: string;
    runtime_version?: string;
    runtime_generation?: string;
    failure_code?: string;
    rows?: Array<JsonValue>;
    [key: string]: JsonValue | undefined;
  };
}

export interface WorkflowResultsResponse {
  run_id?: string;
  workflow_revision?: number;
  expired?: boolean;
  steps?: Array<WorkflowStepResult | WorkflowProfileResult>;
  artifacts?: Array<WorkflowArtifactEntry>;
}

export interface WorkflowExportResponse {
  run_id?: string;
  format?: string;
  content?: string;
}

export interface CacheCleanResponse {
  removed_items?: number;
  freed_bytes?: number;
  formatted_freed?: string;
}

export interface UpdatePreferences {
  app_auto_update: boolean;
  browser_core_auto_update: boolean;
  clean_old_versions_on_update: boolean;
}

export interface UpdateCheckReport {
  channel?: string;
  state?: string;
  offerId?: string;
  app?: {
    current_version?: string;
    latest_version?: string;
    update_available?: boolean | null;
  };
  browsers?: Array<{
    name?: string;
    current?: string;
    latest?: string;
    update_available?: boolean;
  }>;
}

export interface AttachResponse {
  port?: number;
  wsEndpoint?: string;
  ok?: boolean;
}

export interface IpCheckResponse {
  profile_id?: string;
  ready?: boolean;
  ip?: string;
  country?: string;
  timezone?: string;
  detail?: string;
}

export interface CollisionsResponse {
  collisions?: Array<JsonValue>;
}

export interface ProxyTestResponse {
  ok?: boolean;
  ip?: string;
  country?: string;
  latencyMs?: number;
  error?: string;
}

export interface ProxyBatchTestResponse {
  tested: number;
  ok: number;
}

export interface ProxyRotateResponse {
  rotated?: boolean;
  previousIp?: string;
  ip?: string;
  error?: string;
}

export interface CookiesResponse {
  cookies?: Array<{
    domain?: string;
    name?: string;
    value?: string;
    path?: string;
  }>;
}
