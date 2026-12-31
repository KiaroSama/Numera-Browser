/* global console, process */
// Writes web/out/ci-source.json binding the Next.js + Rust WASM static export
// to the exact Git SHA, dirty state, and web/package.json version.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const webRoot = path.resolve(import.meta.dirname, "..");
const repoRoot = path.resolve(webRoot, "..");
const outDir = path.join(webRoot, "out");
const pkg = JSON.parse(fs.readFileSync(path.join(webRoot, "package.json"), "utf8"));

const git = (args) => execFileSync("git", args, { cwd: repoRoot, encoding: "utf8" }).trim();

const sourceSha = git(["rev-parse", "HEAD"]);
const sourceDirty = git(["status", "--porcelain"]).length > 0;

fs.mkdirSync(outDir, { recursive: true });
const provenance = {
  source_sha: sourceSha,
  source_dirty: sourceDirty,
  version: pkg.version,
  runtime: "nextjs-static+rust-wasm32",
};

const dest = path.join(outDir, "ci-source.json");
fs.writeFileSync(dest, `${JSON.stringify(provenance, null, 2)}\n`);
console.log(`Wrote ${path.relative(repoRoot, dest)}:`, JSON.stringify(provenance));
