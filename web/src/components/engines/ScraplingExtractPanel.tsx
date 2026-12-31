"use client";

import { useCallback, useMemo, useRef, useState } from "react";
import { Play, RefreshCw, Square } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button, Input, Select } from "@/components/ui/primitives";
import type {
  JsonValue,
  OwnedPageRecord,
  ScraplingExtractResponse,
  ScraplingStatusResponse,
} from "@/core/api-types";
import { useNativeInputSync } from "@/lib/native-input";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

function makeJobId(): string {
  const bytes = new Uint8Array(16);
  if (typeof crypto !== "undefined" && typeof crypto.getRandomValues === "function") {
    crypto.getRandomValues(bytes);
  } else {
    for (let i = 0; i < bytes.length; i++) {
      bytes[i] = Math.floor(Math.random() * 256);
    }
  }
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
  return `extract-${hex}`;
}

function validateOrigin(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.length > 2048) {
    return null;
  }
  try {
    const parsed = new URL(trimmed);
    if (
      (parsed.protocol !== "http:" && parsed.protocol !== "https:") ||
      !parsed.hostname ||
      parsed.username !== "" ||
      parsed.password !== "" ||
      parsed.pathname !== "/" ||
      parsed.search !== "" ||
      parsed.hash !== ""
    ) {
      return null;
    }
    return parsed.origin;
  } catch {
    return null;
  }
}

function validateUrlForOrigin(raw: string, origin: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.length > 2048) {
    return null;
  }
  try {
    const parsed = new URL(trimmed);
    if (
      parsed.origin !== origin ||
      parsed.username !== "" ||
      parsed.password !== "" ||
      parsed.hash !== ""
    ) {
      return null;
    }
    return parsed.toString();
  } catch {
    return null;
  }
}

export function ScraplingExtractPanel({
  scrapling,
}: {
  scrapling: ScraplingStatusResponse | null;
}) {
  const { profiles, config } = useApp();
  const [profileId, setProfileId] = useState("");
  const [mode, setMode] = useState("owned_html");
  const [pageRef, setPageRef] = useState("");
  const [origin, setOrigin] = useState("");
  const [selector, setSelector] = useState("");
  const [pageUrl, setPageUrl] = useState("");
  const [extractLinks, setExtractLinks] = useState(false);
  const [adaptive, setAdaptive] = useState(false);
  const [pierceShadow, setPierceShadow] = useState(false);
  const [loadDom, setLoadDom] = useState(false);
  const [newContext, setNewContext] = useState(false);

  const [pagesByProfile, setPagesByProfile] = useState<Record<string, Array<OwnedPageRecord>>>({});
  const [pageStatus, setPageStatus] = useState<Record<string, string>>({});
  const [loadingPages, setLoadingPages] = useState(false);

  const [jobId, setJobId] = useState<string | null>(null);
  const [canceling, setCanceling] = useState(false);
  const [preview, setPreview] = useState<ScraplingExtractResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  const profileRef = useRef<HTMLSelectElement>(null);
  const modeRef = useRef<HTMLSelectElement>(null);
  const pageRefEl = useRef<HTMLSelectElement>(null);
  const urlRef = useRef<HTMLInputElement>(null);
  const originRef = useRef<HTMLInputElement>(null);
  const selectorRef = useRef<HTMLInputElement>(null);

  const handleProfileChange = useCallback((next: string) => {
    setProfileId(next);
    setPageRef("");
    setError(null);
  }, []);

  useNativeInputSync(profileRef, "change", handleProfileChange);
  useNativeInputSync(modeRef, "change", setMode);
  useNativeInputSync(pageRefEl, "change", setPageRef);
  useNativeInputSync(urlRef, "input", setPageUrl);
  useNativeInputSync(originRef, "input", setOrigin);
  useNativeInputSync(selectorRef, "input", setSelector);

  const runningProfiles = useMemo(() => profiles.filter((p) => p.status === "running"), [profiles]);

  const activeProfile = useMemo(
    () => profiles.find((p) => p.id === profileId) ?? null,
    [profiles, profileId],
  );

  const isChromium = useMemo(() => {
    if (!activeProfile) {
      return false;
    }
    const engine = activeProfile.engine || config.default_engine || "cloak";
    return engine !== "camoufox";
  }, [activeProfile, config.default_engine]);

  const cdpReady = scrapling?.capabilities?.cdp_attach_runtime_ready === true;
  const scraplingActive =
    scrapling?.health === "healthy" || scrapling?.ready === true || scrapling?.installed === true;
  const isIsolated = mode === "isolated_http";
  const isCdp = mode === "cdp_attach";

  const pages = profileId ? (pagesByProfile[profileId] ?? []) : [];

  const loadPages = async (targetProfile: string) => {
    const id = targetProfile || profileRef.current?.value || "";
    if (!id) {
      return;
    }
    setLoadingPages(true);
    setPageStatus((prev) => ({ ...prev, [id]: "" }));
    try {
      const res = await api.listProfilePages(id);
      const list = Array.isArray(res.pages) ? res.pages : [];
      setPagesByProfile((prev) => ({ ...prev, [id]: list }));
      setPageStatus((prev) => ({
        ...prev,
        [id]: list.length === 0 ? "No eligible pages found." : "",
      }));
    } catch (error_) {
      setPageStatus((prev) => ({
        ...prev,
        [id]: errorMessage(error_, "Could not load open pages."),
      }));
    } finally {
      setLoadingPages(false);
    }
  };

  const runExtract = async () => {
    setError(null);
    setPreview(null);
    const currentMode = modeRef.current?.value || mode;
    const currentOrigin = originRef.current?.value ?? origin;
    const currentSelector = (selectorRef.current?.value ?? selector).trim();
    const currentProfile = profileRef.current?.value ?? profileId;
    const currentPage = pageRefEl.current?.value ?? pageRef;
    const currentUrl = urlRef.current?.value ?? pageUrl;

    const cleanOrigin = validateOrigin(currentOrigin);
    if (!cleanOrigin) {
      setError("Enter only the authorized page origin (http:// or https://), without a path.");
      return;
    }
    if (!currentSelector || currentSelector.length > 512) {
      setError("Enter a CSS selector of 1 to 512 characters.");
      return;
    }

    const body: Record<string, JsonValue> = {
      schema_version: 1,
      job_id: makeJobId(),
      origin: cleanOrigin,
      selectors: [currentSelector],
      mode: currentMode,
      extract_links: extractLinks,
      adaptive,
    };
    if (pierceShadow) {
      body.pierce_shadow = true;
    }
    if (loadDom) {
      body.load_dom = true;
    }

    if (currentMode === "isolated_http") {
      const validUrl = validateUrlForOrigin(currentUrl, cleanOrigin);
      if (!validUrl) {
        setError("Enter a URL at the authorized origin without credentials or a fragment.");
        return;
      }
      body.url = validUrl;
    } else {
      if (!currentProfile) {
        setError("Choose a running profile first.");
        return;
      }
      body.profile_id = currentProfile;
      if (currentPage) {
        body.page_ref = currentPage;
      }
      if (currentMode === "cdp_attach") {
        body.new_context = newContext;
      }
    }

    const activeJobId = String(body.job_id);
    setJobId(activeJobId);
    setCanceling(false);
    try {
      const res = await api.extractScrapling(body);
      setPreview(res);
    } catch (error_) {
      setError(errorMessage(error_, "Extraction request failed."));
    } finally {
      setJobId((cur) => (cur === activeJobId ? null : cur));
      setCanceling(false);
    }
  };

  const cancelExtract = async () => {
    if (!jobId || canceling) {
      return;
    }
    setCanceling(true);
    try {
      await api.cancelScraplingExtraction(jobId);
    } catch (error_) {
      setError(errorMessage(error_, "Could not cancel extraction."));
      setCanceling(false);
    }
  };

  const extractDisabled =
    Boolean(jobId) ||
    !scraplingActive ||
    (!isIsolated && !profileId) ||
    (isCdp && (!isChromium || !cdpReady));

  const pageHint = !profileId
    ? "Choose a profile to list its open pages."
    : (pageStatus[profileId] ?? "");

  return (
    <section className="rounded-[6px] border border-line bg-card p-4 space-y-4">
      <div>
        <h4 className="text-[15px] font-medium text-ink">Extract from a page</h4>
        <p className="mt-0.5 text-[12px] text-ink-2">
          Enter the exact origin you are authorized to inspect. Use a running profile for owned page
          HTML or CDP attach.
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
        {!isIsolated ? (
          <div className="space-y-1">
            <label htmlFor="parity-extract_profile" className="text-[12px] text-ink-2">
              Profile
            </label>
            <Select
              ref={profileRef}
              id="parity-extract_profile"
              value={profileId}
              onChange={(e) => handleProfileChange(e.target.value)}
            >
              <option value="">Choose profile</option>
              {runningProfiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name || p.id}
                </option>
              ))}
            </Select>
          </div>
        ) : null}

        <div className="space-y-1">
          <label htmlFor="parity-extract_mode" className="text-[12px] text-ink-2">
            Extraction mode
          </label>
          <Select
            ref={modeRef}
            id="parity-extract_mode"
            value={mode}
            onChange={(e) => setMode(e.target.value)}
          >
            <option value="owned_html">Owned page HTML</option>
            <option value="isolated_http">Isolated HTTP</option>
            <option value="cdp_attach" disabled={!(isChromium && cdpReady)}>
              CDP attach (Chromium)
            </option>
          </Select>
        </div>

        {isIsolated ? (
          <div className="space-y-1 md:col-span-2">
            <label htmlFor="parity-extract_url" className="text-[12px] text-ink-2">
              Authorized page URL
            </label>
            <Input
              ref={urlRef}
              id="parity-extract_url"
              type="url"
              value={pageUrl}
              onChange={(e) => setPageUrl(e.target.value)}
              placeholder="https://example.org/page"
            />
          </div>
        ) : (
          <div className="space-y-1 md:col-span-2">
            <label htmlFor="parity-extract_page" className="text-[12px] text-ink-2">
              Page
            </label>
            <div className="flex gap-2">
              <Select
                ref={pageRefEl}
                id="parity-extract_page"
                value={pageRef}
                disabled={!profileId}
                onChange={(e) => setPageRef(e.target.value)}
              >
                <option value="">Auto (only when one eligible page matches)</option>
                {pages.map((p) => (
                  <option key={p.page_ref} value={p.page_ref}>
                    {p.title ? `${p.origin} · ${p.title}` : p.origin}
                  </option>
                ))}
                {pageRef && !pages.some((p) => p.page_ref === pageRef) ? (
                  <option value={pageRef}>Previous page unavailable; choose another page</option>
                ) : null}
              </Select>
              <Button
                variant="outline"
                size="md"
                data-action="parity-pages"
                data-id={profileId}
                disabled={loadingPages || !profileId}
                onClick={() => void loadPages(profileId)}
              >
                <RefreshCw className="h-3.5 w-3.5" />
                Refresh pages
              </Button>
            </div>
            {pageHint ? (
              <p role="status" className="text-[12px] text-ink-muted">
                {pageHint}
              </p>
            ) : null}
          </div>
        )}

        <div className="space-y-1">
          <label htmlFor="parity-extract_origin" className="text-[12px] text-ink-2">
            Authorized page origin
          </label>
          <Input
            ref={originRef}
            id="parity-extract_origin"
            type="url"
            value={origin}
            onChange={(e) => setOrigin(e.target.value)}
            placeholder="https://example.org"
          />
        </div>

        <div className="space-y-1">
          <label htmlFor="parity-extract_selector" className="text-[12px] text-ink-2">
            CSS selector
          </label>
          <Input
            ref={selectorRef}
            id="parity-extract_selector"
            type="text"
            value={selector}
            onChange={(e) => setSelector(e.target.value)}
            placeholder="main"
          />
        </div>
      </div>

      <div className="flex flex-wrap gap-x-5 gap-y-2 text-[12px] text-ink-2">
        <label className="inline-flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            checked={extractLinks}
            onChange={(e) => setExtractLinks(e.target.checked)}
          />
          Extract links
        </label>
        <label className="inline-flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            checked={adaptive}
            onChange={(e) => setAdaptive(e.target.checked)}
          />
          Match selectors adaptively
        </label>
        <label className="inline-flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            checked={pierceShadow}
            onChange={(e) => setPierceShadow(e.target.checked)}
          />
          Pierce open Shadow DOM
        </label>
        <label className="inline-flex items-center gap-2 cursor-pointer">
          <input type="checkbox" checked={loadDom} onChange={(e) => setLoadDom(e.target.checked)} />
          Wait for full load
        </label>
        {isCdp ? (
          <label className="inline-flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={newContext}
              onChange={(e) => setNewContext(e.target.checked)}
            />
            Use a new CDP context
          </label>
        ) : null}
      </div>

      <div className="flex items-center gap-2">
        <Button
          variant="primary"
          size="sm"
          data-action="scrapling-extract"
          disabled={extractDisabled}
          onClick={() => void runExtract()}
        >
          <Play className="h-3.5 w-3.5" />
          Extract page
        </Button>
        {jobId ? (
          <Button
            variant="danger"
            size="sm"
            data-action="scrapling-extract-cancel"
            data-id={jobId}
            disabled={canceling}
            onClick={() => void cancelExtract()}
          >
            <Square className="h-3.5 w-3.5" />
            Cancel extraction
          </Button>
        ) : null}
        {!scraplingActive ? (
          <span className="text-[12px] text-ink-muted">
            Extraction requires an active Scrapling runtime.
          </span>
        ) : null}
      </div>

      {error ? (
        <p role="alert" className="text-[12px] text-danger">
          {error}
        </p>
      ) : null}

      {preview ? (
        <div className="space-y-2 border-t border-line-subtle pt-3">
          <h4 className="text-[14px] font-medium text-ink">Extraction preview</h4>
          <dl className="grid grid-cols-2 sm:grid-cols-4 gap-2 text-[12px]">
            {[
              ["Status", preview.status ?? "—"],
              ["Page", preview.page_ref ?? "—"],
              ["Runtime", preview.runtime_version ?? "—"],
              ["Runtime generation", preview.runtime_generation ?? "—"],
              ["Links", Array.isArray(preview.links) ? preview.links.length : 0],
              ["Truncated", preview.truncated ? "Yes" : "No"],
              [
                "Warnings",
                Array.isArray(preview.warnings) && preview.warnings.length > 0
                  ? preview.warnings.join(", ")
                  : "None",
              ],
            ].map(([label, val]) => (
              <div
                key={String(label)}
                className="rounded-[4px] border border-line-subtle bg-panel px-2.5 py-1.5"
              >
                <dt className="text-ink-muted">{String(label)}</dt>
                <dd className="text-ink font-mono text-[11px] break-all">{String(val)}</dd>
              </div>
            ))}
          </dl>
          {preview.failure_code ? (
            <p className="text-[12px] text-danger">
              Failure: <code>{preview.failure_code}</code>
            </p>
          ) : null}
          <pre className="ps-code max-h-[260px] overflow-auto rounded-[4px] border border-line-subtle bg-panel p-3 font-mono text-[12px] text-ink-row whitespace-pre-wrap">
            {JSON.stringify(preview.rows ?? [], null, 2)}
          </pre>
        </div>
      ) : null}
    </section>
  );
}
