/* global console */
// Extracts every real `.route("...")` path defined in engine-rust/src/http
// into web/src/api/engine-routes.json for the endpoint contract test.
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "../..");
const httpDir = path.join(root, "engine-rust/src/http");
const outFile = path.join(root, "web/src/api/engine-routes.json");

const routes = new Set();
const routeRe = /\.route\(\s*"([^"]+)"/g;

for (const entry of fs.readdirSync(httpDir, { withFileTypes: true })) {
  if (!entry.isFile() || !entry.name.endsWith(".rs") || entry.name.endsWith("_tests.rs")) {
    continue;
  }
  const src = fs.readFileSync(path.join(httpDir, entry.name), "utf8");
  for (const m of src.matchAll(routeRe)) {
    const p = m[1];
    if (p.startsWith("/api/")) {
      routes.add(p);
    }
  }
}

// Include OpenAPI paths too for completeness (some nested routes are built via router merge)
const openapiPath = path.join(httpDir, "documentation-assets/openapi.json");
if (fs.existsSync(openapiPath)) {
  const oa = JSON.parse(fs.readFileSync(openapiPath, "utf8"));
  for (const p of Object.keys(oa.paths ?? {})) {
    if (p.startsWith("/api/")) {
      routes.add(p);
    }
  }
}

const sorted = Array.from(routes).sort();
fs.writeFileSync(outFile, `${JSON.stringify(sorted, null, 2)}\n`);
console.log(`Extracted ${sorted.length} real engine API routes -> ${path.relative(root, outFile)}`);
