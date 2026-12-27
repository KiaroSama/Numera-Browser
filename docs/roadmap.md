# Roadmap

This document tracks the live architecture and release roadmap for Numera Browser.

## Responsibility Boundary

Numera Browser manages profiles and product workflows. Browser execution belongs in the worker and, later, in the separate Core runtime.

| Layer | Owner | Responsibilities |
| --- | --- | --- |
| Manager | Numera Browser (`Numera Browser`, `Numera-Browser-cli`, `numera-engine`) | Profiles, folders, proxy pool, settings, workflows, job queue, optional Scrapling integration, and update control. |
| Worker | `numera-browser-runtime` | Receive admitted profile options, translate them to the selected browser SDK, report readiness, and shut down owned processes cleanly. |
| Core (planned) | Numera Core Browser (separate repository, NCB-2 contract) | Browser binary bundles, profile locks, process ownership, network stack, native Chromium/Firefox identity enforcement, and rollback-safe updates. |

Current builds still launch third-party Chromium and Firefox runtimes through `numera-browser-runtime`. The optional Scrapling parser and its independent updater stay inside the Manager.

## Audit Closure Summary (v0.38.0 to v0.40.0)

| Range | Status | Summary |
| --- | --- | --- |
| B01-B13 | Closed in v0.38.0-v0.40.0 | Verified TLS for HTTPS upstream proxies before credentials (B01), secret redaction in detached job diagnostics (B02), sandboxed launch defaults (B03), malformed schedule preservation (B04), CLI updater routing (B05), honest workflow failure outcomes (B06), cancellable pending startup and bounded bulk stops (B07-B08), Camoufox mobile rejection and persisted effective identity (B09-B10), optional Scrapling extraction worker and independent updater (B11-B12), and expanded workflow execution and retained run history (B13). |
| R01-R08 | Closed in v0.39.0 | Kept detached cookie exports inside the allowed root, adopted dot-free Scrapling generation IDs, validated repair and rollback through the normal loader, aligned workflow deletion modes, reported aggregate fleet outcomes across CLI/HTTP/MCP, wired the prepared HTTPS relay into launches, and added bounded workflow previews with JSON/CSV export and explicit page selection. |
| R09-R10 | Closed in v0.40.0 | Recovered failed first-time Scrapling installs (R09) and separated isolated HTTP fetch failures from parser runtime health (R10). |
| N01-N03 | Closed in v0.40.0 | Wired native CLI `extract` and `support` aliases (N01), required valid bounded readiness responses before opening the desktop dashboard (N02), and replaced a yanked `sha2` release with `sha2` 0.11.3 (N03). |

## B14 and `numera_core_v2` Status

B14 remains open by design. `Numera Core Browser` is a separate greenfield repository implementing the proposed NCB-2 contract (`numera_core_v2`, major version 2).

- This repository does not modify `Numera Core Browser` and does not bundle a Core executable.
- `GET /api/providers/numera-core-v2` reports the real local state (`missing`, `incompatible`, or `installed`).
- Selecting `numera_core_v2` never falls back to a legacy browser backend.

## v0.80.0 Deliverables

- **Frameless close corner & ViewTransition sweep**: Hides `TAURI_DRAG_RESIZE_BORDERS` when maximized so `(right - 1, top)` closes immediately; applies complementary `clip-path` to both `old` and `new` ViewTransition root layers and defers `sync_native_theme()`.
- **1:1 GoLogin layout with Numera Purple**: `Roboto` typography, logo-free `32px` titlebar, sidebar full-width purple `Add profile | ⌄` split button (with `Quick profile`), full-width `New Browser Profile` builder, segmented `Proxy` mode pills with paste helper, readable Scrapling status grid, and outlined `Run` buttons.
- **Rust `1.101.0` & `Uninstall.exe`**: All crates, workflows, badges, and receipts target Rust `1.101.0`, and Windows ships Authenticode-signed `Uninstall.exe`.

## v0.70.0 Deliverables

- **GoLogin Saturn UI rebuild**: dark (`#191a23`/`#191a24`/`#1e1f2b`/`#2c2d3d`/`#008065`) and light (`#f9f9fa`/`#fafafa`/`#ffffff`/`#f6f6f6`/`#007a60`) palettes meeting WCAG 2.2 AA (`>= 4.5:1`), thin-stroke outline icons, collapsible `56px` icon rail, `API & MCP` shortcut, green `Add profile` split button, and `Run`/`Stop` row actions while preserving random `ferrav` avatars and custom `Logo.svg`.
- **Frameless custom titlebar & native clipboard bridge**: `decorations: false` with a `32px` `.gl-titlebar` backed by authenticated `POST /window` (`minimize`, `toggle-maximize`, `close`, `start-dragging`), plus `POST /clipboard` fallback (Win32 `CF_UNICODETEXT` / Linux `wl-copy`, `xclip`, `xsel`).
- **In-page 8-tab profile builder & quick drawer**: `New / Edit Browser Profile` opens in-page with `Overview`, `Proxy`, `Timezone`, `Extensions`, `Bookmarks`, `Geolocation`, `Cookies`, and `Advanced` tabs alongside the docked `Profile Summary`; inline `Settings ›` opens the right-hand Quick Profile Settings drawer.
- **Synchronized theme sweep & idle render optimization**: moves theme/DOM updates inside `document.startViewTransition`'s callback, pre-sizes the WebGL overlay canvas before transition start, skips redundant `set_inner_html` on idle polls, and pre-allocates render strings.
- **Developer host cleanup**: stale `/usr/local/bin/cloakbrowser` symlink removed on the developer WSL host.

## v0.60.0 Deliverables

- **Complete local catalogs & GoLogin local parity**: `engine-rust/src/catalog/` embeds `10` WebGL vendors / `555` renderers, `251` IANA timezones, `563` BCP-47 languages (`Accept-Language` formatting), `214` fonts, `148` countries, `53` Chrome/Orbita versions, `46` desktop and `24` Android resolutions, `11` CPU threads, `7` RAM sizes, `6` OS presets (including Mac ARM), `23` default bookmarks, `8` geolocation accuracy steps (`10–100 m`), and `18` table columns, mirrored on HTTP `/api/catalog[/{section}]` and `Numera-Browser-cli catalog`.
- **All 17 Scrapling `0.5.4` tools**: exposed across worker, engine, CLI (`scrapling tools|run`), HTTP (`/api/scrapling/tools[/{name}]`), stdio/HTTP MCP, and the categorized `Engines > Scrapling` panel.
- **Stable modals, maximized startup, & DWM titlebar sync**: scroll restoration + `.ps-steady` animation guard stop jumps during edits; desktop launches OS-maximized and syncs Windows DWM Dark/Light frames immediately.
- **Windows uninstaller, new logo, signing & Help Donate**: MSI-only Windows package bundles `Uninstall.exe` (with embedded `Logo.svg` icon, Control Panel `ARPPRODUCTICON`, and Start Menu shortcut); Authenticode signs `Numera-Browser-cli.exe` and `Uninstall.exe`; Help menu shows all 8 wallet Copy buttons and allowlisted GitHub links.
- **Upstream notes**: upstream `daijro/camoufox` transitioned to `daijro/camoucat` (targeting Firefox 159-beta trains), and `CloakHQ/CloakBrowser` ships Chromium 159 (`v0.8.1` wrappers). On developer WSL hosts, `/usr/local/bin/cloakbrowser` may remain if installed root-owned; remove manually with `sudo rm /usr/local/bin/cloakbrowser` if unwanted.

## v0.50.0 Deliverables

- **Dedicated CLI/MCP binary**: ship `Numera-Browser-cli` (`Numera-Browser-cli.exe` on Windows) alongside `Numera Browser` (`Numera Browser.exe` on Windows). Keep `engine/numera-engine` and `engine/numera-browser-runtime` sidecars for desktop compatibility.
- **Windows MSI-only installer**: target `msi` only on Windows with standard Add/Remove Programs uninstall, alongside Windows Portable and CLI-only archives and Linux AppImage, DEB, Portable, and CLI-only archives across 64-bit x64 and arm64.
- **Scrapling 0.5.4**: upgrade the optional parser runtime from `0.5.2` (removing vulnerable `orjson`) to `0.5.4` with `msgspec`, `SCRAPLING_INTERNAL_REQUESTS=0`, `pierce_shadow`, and `load_dom` exposed on all four surfaces.
- **Fingerprint Audit**: cross-field consistency checks returning a 0-100 score, grade (`good`, `warn`, `risk`), and remediation findings without mutating profiles or launching browsers.
- **Profile Trash and Restore**: atomic soft-delete store under `<data_dir>/trash/<profile_id>/` preserving companion metadata without deleting vault secrets or storing secret values in metadata.
- **Command Palette and Quick Search**: keyboard-first `Ctrl+K` search across allowlisted profile fields, proxy fields, and built-in workspace actions, excluding secret fields.
- **Precision Command-Center UI**: dark-first Rust/WASM dashboard with coordinated high-contrast light mode and WCAG 2.2 AA accessibility across desktop and mobile viewports.
- **800-line file ceiling**: split all oversized source and test files so no tracked code or test file exceeds 800 lines.
- **Real CI coverage**: enforce `>85%` Rust line coverage in GitHub Actions and publish live coverage badge assets via GitHub Pages alongside live `CI` and `Gitleaks` status badges.

## Permanent 4-Surface Parity Rule

Every user-facing capability must stay synchronized across all four surfaces:

1. **CLI** (`Numera-Browser-cli`)
2. **HTTP + OpenAPI** (`numera-engine serve`, `/api/*`, `/openapi.json`)
3. **MCP** (stdio and HTTP bridge tools)
4. **GUI** (Rust/WASM Dashboard in `Numera Browser`)

`engine-rust/src/parity_inventory.rs` holds the shared typed registry of capability IDs, CLI commands, HTTP routes, MCP tools, and dashboard surfaces. Adding, renaming, or removing a capability requires updating all four surfaces and the inventory in the same change.
