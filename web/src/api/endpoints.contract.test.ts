import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import engineRoutes from "./engine-routes.json";

function normalize(p: string): string {
  const base = p.split("?")[0] ?? p;
  return base.replaceAll(/\$\{[^}]+\}/g, "{}").replaceAll(/\{[^}]+\}/g, "{}");
}

describe("endpoints.ts API route contract", () => {
  it("calls only real routes defined in engine-rust/src/http", () => {
    const src = fs.readFileSync(path.join(import.meta.dirname, "endpoints.ts"), "utf8");
    const allowed = new Set(engineRoutes.map(normalize));
    const re = /["`](\/api\/[^"`]+)["`]/g;
    const found: Array<string> = [];
    const missing: Array<string> = [];
    for (const m of src.matchAll(re)) {
      const raw = m[1]!;
      found.push(raw);
      if (!allowed.has(normalize(raw))) {
        missing.push(raw);
      }
    }
    expect(found.length).toBeGreaterThan(50);
    expect(missing).toEqual([]);
  });
});
