import { describe, expect, it, vi } from "vitest";
import {
  avatarColor,
  avatarInitials,
  cn,
  copyToClipboard,
  countryFlag,
  errorMessage,
  formatRelativeTime,
  parseProxySummary,
  safeExternalUrl,
  sanitizeCookieDomains,
} from "./utils";

describe("lib/utils", () => {
  it("merges Tailwind classes with cn", () => {
    expect(cn("px-2 py-1", "px-4")).toBe("py-1 px-4");
  });

  it("produces deterministic avatar color and initials", () => {
    expect(avatarColor("abc")).toBe(avatarColor("abc"));
    expect(avatarColor("abc")).toMatch(/^#[0-9a-f]{6}$/);
    expect(avatarInitials("   ")).toBe("NB");
    expect(avatarInitials("Paypal")).toBe("PA");
    expect(avatarInitials("Paypal BE")).toBe("PB");
  });

  it("formats relative times", () => {
    expect(formatRelativeTime(null)).toBe("Never");
    expect(formatRelativeTime("never")).toBe("Never");
    expect(formatRelativeTime("not-a-date")).toBe("not-a-date");
    expect(formatRelativeTime(Date.now() - 5000)).toBe("Just now");
    expect(formatRelativeTime(Date.now() - 120_000)).toBe("2m ago");
    expect(formatRelativeTime(Date.now() - 7_200_000)).toBe("2h ago");
    expect(formatRelativeTime(Date.now() - 172_800_000)).toBe("2d ago");
    expect(formatRelativeTime(Date.now() - 40 * 86_400_000)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(formatRelativeTime(Math.floor(Date.now() / 1000) - 10)).toBe("Just now");
  });

  it("parses proxy summaries and flags", () => {
    expect(parseProxySummary(null)).toBe("No proxy");
    expect(parseProxySummary({ host: "" })).toBe("No proxy");
    expect(parseProxySummary({ host: "127.0.0.1", port: 8080 })).toBe("127.0.0.1:8080");
    expect(parseProxySummary({ host: "proxy.local" })).toBe("proxy.local");
    expect(countryFlag("US")).toBe("🇺🇸");
    expect(countryFlag("us")).toBe("🇺🇸");
    expect(countryFlag("")).toBe("");
    expect(countryFlag("1A")).toBe("");
  });

  it("validates external URLs and groups cookie domains", () => {
    expect(safeExternalUrl("https://github.com/KiaroSama/Numera-Browser")).toBe(
      "https://github.com/KiaroSama/Numera-Browser",
    );
    expect(safeExternalUrl("javascript:alert(1)")).toBeNull();
    expect(safeExternalUrl("invalid")).toBeNull();

    const grouped = sanitizeCookieDomains([
      { domain: ".example.com" },
      { domain: "example.com" },
      { domain: "sub.test.org" },
      null,
      { domain: "" },
    ]);
    expect(grouped).toEqual([
      { domain: "example.com", count: 2 },
      { domain: "sub.test.org", count: 1 },
    ]);
    expect(sanitizeCookieDomains("not-an-array")).toEqual([]);
  });

  it("falls back cleanly when clipboard API is unavailable", async () => {
    const execMock = vi.fn(() => true);
    Object.defineProperty(document, "execCommand", { value: execMock, configurable: true });
    expect(await copyToClipboard("hello")).toBe(true);
    expect(execMock).toHaveBeenCalledWith("copy");
  });

  it("extracts Error messages or returns the fallback", () => {
    expect(errorMessage(new Error("boom"), "fallback")).toBe("boom");
    expect(errorMessage("raw", "fallback")).toBe("fallback");
    expect(errorMessage(null, "fallback")).toBe("fallback");
  });
});
