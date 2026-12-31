import { describe, expect, it } from "vitest";
import {
  applyOsPreset,
  auditProfile,
  changeLocale,
  engineLabel,
  formatAcceptLanguage,
  formatBytes,
  getMetadata,
  newProfile,
} from "./index";

describe("core WASM wrapper fallbacks", () => {
  it("exposes metadata and engine labels", () => {
    expect(getMetadata().engines.length).toBeGreaterThanOrEqual(4);
    expect(engineLabel("cloak")).toBe("CloakBrowser");
    expect(engineLabel(null)).toBe("Playwright");
    expect(engineLabel("custom")).toBe("custom");
  });

  it("creates, audits, and updates profiles cleanly", () => {
    const p = newProfile("Work", "cloak");
    expect(p.folder).toBe("Work");
    expect(auditProfile(p).grade).toBe("good");

    const bad = { ...p, os: "Windows", webglRenderer: "Apple M2" };
    expect(auditProfile(bad).grade).toBe("risk");

    expect(applyOsPreset(p, "mac-arm").osPreset).toBe("mac-arm");
    expect(changeLocale(p, "fa-IR").locale).toBe("fa-IR");
  });

  it("formats accept-language headers and byte sizes", () => {
    expect(formatAcceptLanguage([])).toBe("en-US,en;q=0.9");
    expect(formatAcceptLanguage(["en-US", "fa-IR"])).toBe("en-US,fa-IR;q=0.9");
    expect(formatBytes(512)).toBe("1 KiB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.0 MiB");
    expect(formatBytes(3 * 1024 * 1024 * 1024)).toBe("3.0 GiB");
  });
});
