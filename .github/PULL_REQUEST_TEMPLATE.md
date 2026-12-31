## What & why

Describe the change and the reason for it.

## Checklist

- [ ] Relevant Rust tests, formatting and strict Clippy pass
- [ ] Source test identities, kinds and platform conditions remain intact (`cargo run --manifest-path tools/xtask/Cargo.toml --locked -- ci coverage`)
- [ ] Fingerprint validation passes if identity preparation changed
- [ ] Dashboard builds if UI changed (`cargo run --manifest-path dashboard/Cargo.toml --locked --bin dashboard-build -- --core-only && pnpm --dir web install --frozen-lockfile && pnpm --dir web build`)
- [ ] Generated browser runtime and its receipt are current if browser-page Rust changed
- [ ] Docs updated if needed
