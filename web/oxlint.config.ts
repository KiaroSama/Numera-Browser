import cloudflare from "@cloudflare/oxlint-config";
import { defineConfig } from "oxlint";

export default defineConfig({
  extends: [cloudflare],
  options: {
    typeAware: false,
    typeCheck: false,
  },
  ignorePatterns: [".next/**", "out/**", "node_modules/**", "src/core/pkg/**", "src/api/schema.ts"],
  overrides: [
    {
      files: ["scripts/*.mjs"],
      globals: {
        console: "readonly",
        process: "readonly",
      },
    },
  ],
  rules: {
    "typescript/no-explicit-any": "error",
  },
});
