import { describe, expect, it } from "vitest";
import {
  applyOsPreset,
  auditProfile,
  buildBatchProfiles,
  changeLocale,
  coherenceIssues,
  engineLabel,
  formatAcceptLanguage,
  formatBytes,
  getCatalogs,
  getMetadata,
  loadCore,
  newProfile,
  profileWriteDiff,
  regenerateFingerprint,
  webglRenderers,
} from "./index";

describe("core/index pure-TS fallback", () => {
  it("exposes metadata, catalogs, and safe newProfile defaults", async () => {
    await loadCore();
    const meta = getMetadata();
    expect(meta.os).toContain("Windows");
    expect(getCatalogs()).toBeNull();

    const p = newProfile("Ads", "cloak");
    expect(p.folder).toBe("Ads");
    expect(p.engine).toBe("cloak");
    expect(p.os).toBe("Windows");
  });

  it("runs auditProfile, coherenceIssues, presets, locale, and accept-language", () => {
    const p = newProfile("Default", "cloak");
    expect(auditProfile(p).grade).toBe("good");
    const mismatch = { ...p, os: "Windows", webglRenderer: "Apple M3 GPU" };
    const report = auditProfile(mismatch);
    expect(report.score).toBe(55);
    expect(report.grade).toBe("risk");
    expect(report.findings).toHaveLength(1);

    expect(coherenceIssues(p)).toEqual([]);
    expect(regenerateFingerprint(p)).toEqual(p);
    expect(applyOsPreset(p, "mac-arm").osPreset).toBe("mac-arm");
    expect(changeLocale(p, "de-DE").locale).toBe("de-DE");
    expect(formatAcceptLanguage([])).toBe("en-US,en;q=0.9");
    expect(formatAcceptLanguage(["en-US", "fr-FR", "de-DE"])).toBe("en-US,fr-FR;q=0.9,de-DE;q=0.8");
    expect(webglRenderers("Apple")).toEqual([]);
    expect(profileWriteDiff(p, { ...p, name: "Edited" }).name).toBe("Edited");
    expect(buildBatchProfiles({}, "Default")).toEqual([]);
  });

  it("formats bytes and maps engine labels", () => {
    expect(formatBytes(512)).toBe("1 KiB");
    expect(formatBytes(2_097_152)).toBe("2.0 MiB");
    expect(formatBytes(2_147_483_648)).toBe("2.0 GiB");
    expect(engineLabel("cloak")).toBe("CloakBrowser");
    expect(engineLabel("custom-eng")).toBe("custom-eng");
    expect(engineLabel(null)).toBe("Playwright");
  });
});
