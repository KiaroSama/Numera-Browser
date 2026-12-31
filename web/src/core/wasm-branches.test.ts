import { describe, expect, it, vi } from "vitest";
import { SAMPLE_CATALOGS, SAMPLE_METADATA, SAMPLE_PROFILE } from "@/test/fixtures";

vi.mock("./pkg/numera_core.js", () => ({
  default: vi.fn(async () => undefined),
  core_metadata: () => JSON.stringify(SAMPLE_METADATA),
  core_catalogs: () => JSON.stringify(SAMPLE_CATALOGS),
  core_new_profile: (folder: string, engine: string) =>
    JSON.stringify({ ...SAMPLE_PROFILE, folder, engine }),
  core_demo_profiles: () => JSON.stringify([SAMPLE_PROFILE]),
  core_audit_profile: () => JSON.stringify({ grade: "good", score: 100, findings: [] }),
  core_coherence: () => JSON.stringify(["ok"]),
  core_regenerate_fingerprint: (p: string) => p,
  core_apply_os_preset: (p: string, preset: string) =>
    JSON.stringify({ ...(JSON.parse(p) as object), osPreset: preset }),
  core_change_os: (p: string, os: string) => JSON.stringify({ ...(JSON.parse(p) as object), os }),
  core_change_locale: (p: string, locale: string) =>
    JSON.stringify({ ...(JSON.parse(p) as object), locale }),
  core_format_accept_language: () => "en-US,en;q=0.9",
  core_webgl_renderers: () => JSON.stringify(["ANGLE (NVIDIA)"]),
  core_profile_write: (_b: string, d: string) => d,
  core_next_profile_name: () => "profile 2",
  core_format_bytes: (n: number) => `${n} B`,
  core_os_hardware: () => "{}",
  core_build_batch: () => JSON.stringify([SAMPLE_PROFILE]),
}));

describe("core/index with WASM module loaded", () => {
  it("hydrates from WASM and runs every cachedMod branch", async () => {
    const core = await import("./index");
    const mod = await core.loadCore();
    expect(mod).not.toBeNull();
    // Second call hits cachedMod early return
    expect(await core.loadCore()).toBe(mod);

    expect(core.getMetadata().version).toBe(SAMPLE_METADATA.version);
    expect(core.getCatalogs()?.fonts.length).toBeGreaterThan(0);

    const p = core.newProfile("QA", "cloak");
    expect(p.folder).toBe("QA");
    expect(core.auditProfile(p).score).toBe(100);
    expect(core.coherenceIssues(p)).toEqual(["ok"]);
    expect(core.regenerateFingerprint(p).id).toBe(p.id);
    expect(core.applyOsPreset(p, "mac-arm").osPreset).toBe("mac-arm");
    expect(core.changeLocale(p, "fr-BE").locale).toBe("fr-BE");
    expect(core.formatAcceptLanguage(["en-US"])).toBe("en-US,en;q=0.9");
    expect(core.webglRenderers("Google Inc. (NVIDIA)")).toEqual(["ANGLE (NVIDIA)"]);
    expect(core.profileWriteDiff(p, { ...p, name: "X" }).name).toBe("X");
    expect(core.buildBatchProfiles({}, "QA")).toHaveLength(1);
    expect(core.formatBytes(42)).toBe("42 B");
    expect(core.engineLabel("cloak")).toBe("CloakBrowser");
  });
});
