# Numera Browser dashboard

This crate builds the `numera_core` Rust/WASM core that powers the Next.js
dashboard in [`web/`](../web/). The shipped GUI is a static Next.js export
(`web/out`) built with TypeScript, Tailwind CSS v4, and Radix UI.

The legacy Rust-rendered dashboard code and its WASM DOM tests stay in-tree
until they are retired in a follow-up release. The theme toggle still uses a
directional sweep in both directions while keeping the light and dark palettes,
and switches immediately when reduced motion is preferred.

Build the `numera_core` WASM package and the Next.js static export from the
repository root with Rust `1.101.0`, `wasm32-unknown-unknown`, `wasm-bindgen-cli`
`0.2.129`, Node `24`, and `pnpm`:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
cargo run --locked --manifest-path dashboard/Cargo.toml --bin dashboard-build -- --core-only
pnpm --dir web install --frozen-lockfile
pnpm --dir web build
```

`--core-only` writes the generated bindings into `web/src/core/pkg/`.
`pnpm --dir web build` writes the static site to `web/out/`, and
`node web/scripts/write-provenance.mjs` records source revision, version, and
runtime metadata. The native engine serves `web/out/` at its own origin, and
portable desktop packages stage the same files under `web/`.

For development, run the native engine with `numera-engine serve`, then:

```sh
cargo run --locked --manifest-path dashboard/Cargo.toml --bin dashboard-dev
```

The development server listens on `127.0.0.1:5173` and forwards `/api/` to
`127.0.0.1:8787`. Production requests use their own origin, including the desktop
shell's dynamically selected port. An explicit `NUMERA_API_URL` environment
variable at build time can override the API location.

When the engine is offline the console shows clearly labelled sample profiles in
memory. A reachable engine that requires authentication shows the token screen.
Saving a stale profile retains the draft, rebases independent edits and asks for
explicit resolution of overlapping fields. Password controls distinguish retaining,
replacing, clearing and removing a proxy credential. Conflict previews hide secrets.
Software updates and Cloak downloads each require approval of the exact reviewed
target; browser launches never grant download consent.

In a saved profile, use **Advanced → Session cookies** to download JSON or
Netscape cookies. Keep these files private: they can contain active sessions.
The Profiles table can check IP readiness for one profile or stop selected
running windows. The proxy pool labels known countries and shows `--` when the
engine cannot identify the country.

In Settings, check the app and browser cores separately, or choose **App + Browsers**
for a signed release that updates both. You can turn on automatic updates from
the desktop app. The MCP bridge panel shows the local
command without copying any credentials. Supply a valid API token separately
when connecting from another client.

In Engines, a missing or broken Scrapling runtime offers **Repair runtime**.
After resolving a reported local prerequisite, confirm Repair to retry the
reviewed runtime. Prerequisite guidance stays visible after later metadata
checks, and Repair is disabled while an installation is in progress. The engine
revalidates the reviewed package before activation.

The Next.js dashboard runs 29 Vitest suites enforcing at least 85% V8 coverage
on statements, branches, functions, and lines:

```sh
pnpm --dir web fmt:check
pnpm --dir web lint
pnpm --dir web typecheck
pnpm --dir web test
```

The legacy 195-case Rust/WASM inventory remains in
[`tests/vitest-case-inventory.json`](tests/vitest-case-inventory.json) while the
legacy renderer is still in-tree:

```sh
cargo test --locked --manifest-path dashboard/Cargo.toml --all-targets
cargo clippy --locked --manifest-path dashboard/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path dashboard/Cargo.toml --check

# Chrome/Chromium and a matching chromedriver must be available.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
WASM_BINDGEN_TEST_WEBDRIVER_JSON=dashboard/tests/webdriver.json \
cargo test --locked --manifest-path dashboard/Cargo.toml --lib --target wasm32-unknown-unknown
```

Set `CHROMEDRIVER` to the driver path when it is not on `PATH`. On machines where
Chromium has a nonstandard executable path, supply a local WebDriver capability
file with `goog:chromeOptions.binary`. Browser fixtures use Rust closures and real
`Response`, `Blob`, `File`, `AbortSignal` and DOM objects; they require no Python,
Node, npm or browser automation application runtime.
