# Changelog

Format based on [Keep a Changelog](https://keepachangelog.com/).

## [0.10.0] - 2026-12-31

### Added
- **Next.js + TypeScript + Tailwind + Rust WASM dashboard (`web/`):**
  - Replaced the legacy Rust-rendered dashboard DOM with a static-exported Next.js (`16.x`), React, TypeScript, and Tailwind CSS v4 frontend wired directly to the `numera_core` Rust WASM module (`web/src/core/`), matching GoLogin 4.61.0 layout geometry with Numera Purple accents.
  - Added full offline catalogs (563 BCP-47 languages, 10 WebGL vendors / 555 renderers, 251 IANA timezones with UTC offsets, 214 fonts, 53 Chrome versions, desktop & Android resolutions, CPU/RAM options), searchable `Languages` & `Fonts` modals, 8-tab profile builder with live `Profile Summary`, click-to-edit Quick Settings drawer, Bulk Action Bar, `CommandPalette` (`Ctrl+K`), Scrapling 17-tool panel, `Updates` desktop bridge panel, and `Storage` cache cleaner.
  - Wired `pnpm` + `Oxlint` (`@cloudflare/oxlint-config`, 0 warnings / 0 errors) + `Oxfmt` + Vitest V8 coverage enforcing `>= 85%` on statements, branches, functions, and lines across 29 test suites (`91.90%` stmts, `85.21%` branches, `91.54%` funcs, `91.98%` lines).
  - Updated `tools/xtask/src/product.rs` and CI workflows (`dashboard.yml`, `native-ci.yml`, `ci.yml`, `build-desktop.yml`, `container.yml`) to reuse the verified `web/out` artifact across desktop, CLI, and container builds.

### Changed
- **Performance & dependencies:**
  - Cut dashboard first contentful paint from `343 ms` to `87 ms` and CSS payload from `136.8 KB` to `32.1 KB` in static-export measurements.
  - Applied safe dependency patch updates across `engine-rust`, `dashboard`, `desktop/src-tauri`, `tools/xtask`, `browser-page-rust`, and `web/` (`@testing-library/react@16.3.3`, `@types/react@19.3.4`, `@types/react-dom@19.3.0`).
  - Consolidated duplicate error formatting into `errorMessage()` in `web/src/lib/utils.ts` and simplified effect loading in `EnginesScraplingView` and `WorkflowsView`.

## [0.9.3] - 2026-12-30

### Changed
- **Profiles row actions & columns (3-hour GoLogin v4.61.0 parity audit):**
  - Moved `Settings >` (with tooltip `Open quick profile settings`), `Run`/`Stop`, and `…` menu together inside the `Name` column so ultrawide monitors (`3440×1392`) no longer require far-edge mouse travel; removed the far-right `gl-col-actions` column.
  - Aligned default Profiles columns to `Name` (with quick-add `+`), `State`, `Notes`, `Status`, and `Proxy & Location`; moved `Proxy Type` to the optional 4-group Column Settings modal and `toggle-column` allowlist.
  - Grouped the `…` row context menu beside `Run` with hairline dividers (`Settings`, `Folders`, `Clone` | `Cookies`, `Audit`, `Check IP` | `Copy ID`, `Pin / Unpin` | `Delete`).
  - Restyled the Bulk Action Bar beneath the `All profiles` tab row as sleek ghost icon-and-label controls and tightened the `+ Add profile` split menu to 3 items (`Quick profile`, `Edit default profile settings`, `Import profiles`).
  - Refined `titlebar` height to `38px`, softened dark main-panel border contrast against the `#191a24` sidebar while keeping WCAG 2.2 AA tokens and Numera Purple accents, and compacted `Advanced -> Fonts` preview with aligned `Edit`.
- **Quick Settings Side Drawer:**
  - Replaced permanent bordered inputs and `Save` buttons on every row with clean click-to-edit hairline rows (`Name`, `Note`, `Folders`, `Resolution`, `Timezone`, `Launch args`, `Bookmarks`), keeping inline inputs visible only while editing, and styled the docked `.gl-drawer-foot` footer inside the drawer flex container.
- **Settings single-pane navigation & defaults:**
  - Switched left Settings submenu links to interactive `settings-tab` buttons with a right-edge active indicator bar so each tab renders only its own section.
  - Stacked `Disable image loading` and `Disable video autoplay` toggles cleanly on separate rows, added `Language`, `Minimal`/`Maximum screen resolution`, `Profile name template`, 7-pill `Device OS`, and `Display range` / `Browser` dividers in `Default profile settings`, added `API`/`MCP`/`CLI`/`OpenAPI` quick-integration pills in `API & MCP`, and refined `Storage on disk` typography.
- **CI & security maintenance:**
  - Applied Dependabot SHA updates across 9 workflows (`taiki-e/install-action`, `actions/upload-pages-artifact`, `actions/deploy-pages`, `Swatinem/rust-cache`), verified green with `actionlint` and `zizmor`, and cleared all stale Dependabot branches.

## [0.9.2] - 2026-12-29

- Fix the ~1-second startup white-box flash in the Windows desktop shell (`visible: false` in `tauri.conf.json`, runtime `window.set_background_color(...)` + `DWMWA_CAPTION_COLOR` matching the active theme, `/window` `ready` double-rAF reveal with 1800ms OS-themed splash fallback, light-mode media query in `desktop/ui/index.html`, and synchronous `ps-theme` restore script in `dashboard/index.html`).
- Embed full GoLogin 4.61.0 offline catalogs in `dashboard/data/` (`563` BCP-47 languages, `10` WebGL vendors / `555` paired renderers, `251` IANA timezones with UTC offsets, `214` fonts, `53` Chrome versions, `46` desktop + `24` Android resolutions, `11` CPU counts, `7` RAM options, `8` Geolocation accuracy steps `10..100m`, `23` default bookmarks, and `18` column definitions).
- Add authentic GoLogin modals (`Languages` searchable priority modal, `Fonts` searchable checkbox modal, 4-group `Column Settings` modal, `Add custom proxy` HTTP/SOCKS5/SOCKS4 modal, and Bulk Edit modals), `Pin / Unpin` profile action, `Mac ARM` `Processor generation` (`M1..M5`), `Other` switches (`Active session lock`, `Disable image loading`, `Disable video autoplay`, `Enable potentially vulnerable plugins`), 3-mode `Start URL`, live-saving interactive Quick Profile Settings Side Drawer, and `Default profile settings` in Settings.
- Parse GoLogin `Folder::Name::URL` bookmark lines alongside `Name | URL` and retain extended `switchedOff` toggles in `engine-rust/src/conversion.rs`.

## [0.9.1] - 2026-12-29

- Complete GoLogin 4.61.0 interactive behavior parity across the Rust/WASM dashboard: remove the `!proxy` disable and action gate on all 3 external-IP switches (`timezone`, `languages`, `geolocation`), unify `fn toggle(...)` onto GoLogin's `44×22` pill switch track and thumb, fix the crushed `+ Add profile` split-button chevron, auto-fill unused `profile N` names so `Create Profile` starts enabled, and preserve `_rev` while stripping draft-only UI fields before API writes.
- Rebuild all 8 profile editor tabs and live `Profile Summary` to match GoLogin 4.61.0 behavior: `Overview` (6 OS pills, `New Fingerprint`, collapsible Numera engine/tags/notes), `Proxy` (saved proxy picker, combined Type/Host/Port row with trash clear, password eye toggle, live `Check Proxy`), `Timezone` (switch-only when auto; amber warning and 419-zone searchable combobox when manual), `Extensions` (`Add extensions` button, removable chips), `Bookmarks`, `Geolocation` (`Prompt`/`Allow`/`Block`, manual lat/lon/accuracy slider hidden on `Block`), `Cookies`, and `Advanced` (`Navigator` with aligned `User-Agent` and synced `Browser version` plus inline `Languages` `Based on IP` switch, `Fonts` masking and `Edit`, `Mask Media Devices` counts, `Hardware` pills where `WebGL Metadata: Real` hides Vendor/Renderer, `Storage Options`, `Other`, `Start URL` mode, and `WebRTC`).
- Upgrade the Profiles table and Quick Profile Settings drawer: always-visible `Settings ›` and `…` row context menu (including `Check IP`), clickable `Proxy & Location` Quick Proxy popover, inline `Notes` editing, eye-icon Column Settings toggles, fixed column widths for `1440px+` screens, GoLogin key-value drawer essentials, `Refresh fingerprint`, and 5 expandable accordions.
- Implement both AppImageHub PR `#14618` suggestions: start in light mode by default when the OS does not prefer dark (`prefers-color-scheme`) with an `Interface theme` (`System` / `Light` / `Dark`) selector in `Settings > Overview`, and embed AppImageUpdate info via pinned `appimagetool` `1.9.1` (`-u "gh-releases-zsync|KiaroSama|Numera-Browser|latest|Numera_Browser-*-<arch>.AppImage.zsync"`) publishing signed `.zsync` files alongside both Linux AppImages (`20` signed assets, `40` release files).
- Enable `bundle.windows.allowDowngrades: true` in Tauri WiX config so the `0.9.1` Windows MSI cleanly upgrades over `0.90.0`.

## [0.90.0] - 2026-12-28

- Match GoLogin 4.61.0 layout across the Rust/WASM dashboard using bundled offline `Roboto` fonts (`300/400/500/700`, OFL) with Numera Purple accents (`#6d5ce8`/`#a599ff` dark, `#5b46e5` light): `48px` frameless titlebar with `46×48` flush window buttons, `246px`/`60px` sidebar, `52px` single-line Profiles bar with search icon, pill tabs, overflow menu (`Import`, `Bulk create`), filter popover, and persistent column-settings popover (`Environment`, `Engine`, `Audit`, `Last active`).
- Default the Profiles table to GoLogin's 5 columns (`Name` with inline `Run`, `State`, `Notes`, `Proxy Type`, `Proxy & Location`) plus bulk checkbox and hover/focus-within row actions; keep an sr-only `<h1>` for WCAG 2.2 AA landmarks.
- Clean up the 8-tab profile builder (`Overview`, `Proxy`, `Timezone`, `Extensions`, `Bookmarks`, `Geolocation`, `Cookies`, `Advanced`): remove redundant per-tab headings and helper prose, switch `Timezone` and `Geolocation` to toggle-first `44×22` external-IP switches, keep `Edit Bookmarks` and compact outlined-accent cookie controls, fix the `Advanced` tab single-column scroll layout (preventing CSS multi-column overflow), and restore purple light-mode / `#e8e9f6` dark-mode values in `Profile Summary`.
- Fix the right-hand quick profile drawer positioning (`position: fixed` under the `48px` titlebar with scrim and card-header spacing) and prevent document-level scroll clipping.
- Rebuild `Settings` with a GoLogin-style `239px` inner anchor nav (`Overview`, `Updates`, `API & MCP`, `Storage & caches`, `About`) and a single `760px` column; align `Proxies` into a single `52px` pill-tab bar with GoLogin column ordering; replace gradient heroes on `Engines & Scrapling` and `Extensions` with calm plain headers; surface legacy Camoufox migration notices directly on `Overview`.
- Fix Linux AppImage compatibility for AppImageHub (`AppImage/appimage.github.io#14618`): build Linux packages on `ubuntu-22.04` / `ubuntu-22.04-arm` LTS runners, enforce a CI `glibc <= 2.35` ELF guard via `objdump -T`, and rename release assets to `Numera_Browser-<version>-x86_64.AppImage` and `Numera_Browser-<version>-aarch64.AppImage`.
- Harden `dashboard/rust/build.rs` by validating `CARGO` resolves to an existing `cargo`/`cargo.exe` binary.

## [0.80.0] - 2026-12-27

- Fix maximized frameless top-right corner close button (`Fitts's Law`): hide Tauri's invisible `TAURI_DRAG_RESIZE_BORDERS` overlay whenever the main window is maximized, lock root viewport scrolling (`overflow: hidden`), and make `.gl-tb-win` buttons flush `46×32` with `0px` margin and radius.
- Fix directional dark/light ViewTransition theme sweep: apply complementary `clip-path: inset(...)` to both `::view-transition-old(root)` and `::view-transition-new(root)` with proper `z-index` layering, and defer `sync_native_theme()` until after the sweep completes.
- Switch brand accent from green back to WCAG 2.2 AA **Numera Purple** (`#6d5ce8` / `#a599ff` dark, `#5b46e5` light) across GoLogin Saturn dark/light surfaces, splash screen, and controls.
- Match GoLogin 4.61.0 layout and `Roboto` typography: remove the logo from the top titlebar, move the full-width purple `Add profile | ⌄` split button to the top of the left sidebar (collapsing to `+` in the `56px` rail, adding `Quick profile`), expand `New Browser Profile` to full width (`minmax(0, 1fr) 328px`) with right-docked `Profile Summary`, replace the `Proxy` toggle row with segmented pills (`Your proxy` | `Without proxy`) plus clipboard paste (`paste-proxy`), restore outlined purple `.ps-actions .gl-run-btn` at rest, and format `Engines & Scrapling` status values cleanly.
- Upgrade pinned Rust toolchain and MSRV across all crates, workflows, `tools/xtask`, `browser-page-rust`, and `README.md` badge to **`1.101.0`** (`rustc 1.101.0 (4fe83d837 2026-12-22)`), and refresh the `gitleaks.yml` SHA-256 pin for `tools/security-scan/Cargo.toml`.
- Rename the packaged Windows uninstaller binary from `Uninstall Numera Browser.exe` to **`Uninstall.exe`** across WiX, `uninstall.rs`, `release.yml`, and Authenticode signing.

## [0.70.0] - 2026-12-27

- Rebuild the Rust/WASM dashboard in the GoLogin Saturn dark (`#191a23` / `#191a24` / `#1e1f2b` / `#2c2d3d` / `#008065`) and light (`#f9f9fa` / `#fafafa` / `#ffffff` / `#f6f6f6` / `#007a60`) layout with WCAG 2.2 AA contrast (`>= 4.5:1`), thin-stroke outline icons, a collapsible `56px` icon rail, an `API & MCP` sidebar shortcut, and a green `Add profile` split button.
- Switch the desktop shell to frameless custom chrome (`decorations: false`, `32px` `.gl-titlebar`) with sidebar toggle, draggable breadcrumb, `Ctrl+K`, theme toggle, and authenticated `POST /window` (`minimize`, `toggle-maximize`, `close`, `start-dragging`).
- Replace the profile editor modal with an in-page **New / Edit Browser Profile** workspace across 8 tabs (`Overview`, `Proxy`, `Timezone`, `Extensions`, `Bookmarks`, `Geolocation`, `Cookies`, `Advanced`) paired with the docked right-hand `Profile Summary` and coherence strip; add a right-hand **Quick Profile Settings** drawer opened from each row's inline `Settings ›` button.
- Fix the directional ViewTransition theme sweep so `app.theme`, native frame sync, and DOM redraw run inside `document.startViewTransition`'s callback, skip the trailing `draw()` on `act == "theme"`, and pre-size the WebGL canvas before the transition starts.
- Add authenticated native OS clipboard copy (`POST /clipboard`, Win32 UTF-16LE `CF_UNICODETEXT` on Windows; `wl-copy`/`xclip`/`xsel` on Linux) with automatic dashboard fallback when WebView2 rejects `navigator.clipboard.writeText`.
- Skip unchanged `root.set_inner_html` updates during idle refreshes and pre-allocate hot render buffers.
- Center `<h1 align="center">Numera Browser</h1>` beneath the logo in `README.md` and update compatible Cargo lockfile dependencies while preserving `oxc_*` and `wasm-bindgen = "=0.2.129"` pins.

## [0.60.0] - 2026-12-26

- Embed complete offline device and preset catalogs under `engine-rust/src/catalog/` (`10` WebGL vendors / `555` renderers, `251` IANA timezones, `563` BCP-47 languages with `Accept-Language` formatting, `214` fonts, `148` countries, `53` Chrome/Orbita versions, `46` desktop resolutions, `24` Android resolutions, `11` CPU thread options, `7` RAM options, `6` OS presets including Mac ARM, `23` default bookmarks, `8` geolocation accuracy steps from `10` to `100 m`, and `18` table columns), exposed via `GET /api/catalog[/{section}]` and `Numera-Browser-cli catalog`.
- Expose all 17 `D4Vinci/Scrapling v0.5.4` tools across the worker, engine, `Numera-Browser-cli scrapling tools|run`, HTTP `/api/scrapling/tools[/{name}]`, stdio/HTTP MCP, and a categorized `Engines > Scrapling` dashboard panel while enforcing origin authorization and SSRF refusal.
- Fix modal/drawer jumping during edits by preserving scroll positions across DOM refreshes and suppressing entrance animations on already-open overlays (`.ps-steady`).
- Default bulk profile delete (`POST /api/profiles/delete`) to recoverable Trash soft-delete (`permanent: false` by default; `permanent: true` remains supported).
- Launch the desktop window maximized (`"maximized": true`) and sync the Windows native titlebar reliably across Dark/Light switches via `DwmSetWindowAttribute` (`20`/`19`) and `SetWindowPos(SWP_FRAMECHANGED)`.
- Replace brand, desktop, dashboard, and Windows executable icons from the updated `Logo.svg` (`docs/brand/*`, `desktop/src-tauri/icons/*`, `dashboard/public/*`).
- Bundle pure-Rust `Uninstall Numera Browser.exe` (with embedded logo icon) in the Windows MSI-only installer with custom WiX `ARPPRODUCTICON`, Start Menu uninstall shortcut, and running-process cleanup (`KillAppBeforeUninstall`).
- Add `engine/Numera-Browser-cli.exe` and `Uninstall Numera Browser.exe` to Windows Authenticode signing (`release.yml` and `.github/actions/numera-authenticode/action.yml`).
- Wire Help menu GitHub repository links through an allowlisted native `/open-external` bridge (`ShellExecuteW` / `xdg-open`) and display `"Address copied."` confirmation on all 8 donation wallet copy buttons.
- Replace the `Roadmap | 37` badge with `Roadmap | live` and unify offline dashboard CLI hints to `Numera-Browser-cli serve`.
- Keep `browser-page-rust` `oxc_*` pinned at `0.161.0` to match the verified `browser-page-build` artifact receipt (PR #177 closed; `0.164.0` deferred until regenerating with Binaryen `wasm2js`).

## [0.50.0] - 2026-12-23

- Add the dedicated `Numera-Browser-cli` executable (Windows `Numera-Browser-cli.exe`, Linux `Numera-Browser-cli`) for headless servers and AI agent MCP clients alongside the desktop `Numera Browser` shell (Windows MSI-only installer with standard Add/Remove Programs uninstall).
- Add a shared typed `parity_inventory` contract keeping CLI, HTTP (+ OpenAPI `0.50.0`), MCP, and the Rust/WASM dashboard synchronized.
- Upgrade optional Scrapling parser runtime from `0.5.2` to `0.5.4`, replacing vulnerable `orjson` with `msgspec 0.23.0` (retaining `frostwork 0.2.2` for `w3lib 2.6.0`), adding `pierce_shadow`, `load_dom`, and `SCRAPLING_INTERNAL_REQUESTS=0`.
- Add cross-field Fingerprint Consistency Audit (`0–100` score + fixes), recoverable Profile Trash & Restore (refusing active sessions and ID conflicts), and workspace Quick Search / `Ctrl+K` Command Palette across all four surfaces.
- Redesign the Pure Rust/WASM dashboard as a dark-first Precision Command-Center with coordinated light mode, WCAG 2.2 AA contrast, semantic landmarks, focus trapping, and responsive layouts.
- Default `clean_old_versions_on_update` to `true`, harden updater cleanup for `old-BUILD.*` and unreferenced Scrapling generations while protecting user data, and add a user-facing **Storage & stale caches** inspector/cleaner showing live reclaimable size across CLI, HTTP, MCP, and GUI.
- Split all 29 oversized Rust source and test files so zero tracked code or test files exceed 800 lines.
- Formally register architecture roadmap `37` in `docs/roadmap.md` and keep the `numera_core_v2` provider boundary explicit.
- Converge dependencies across all seven Cargo manifests (`serde 1.0.230`, `serde_json 1.0.157`, `rustls 0.23.49`, `getrandom 0.4.4`, `ctrlc 3.5.4`, `libc 0.2.192`, `tar 0.4.47`, `zip 9.10.1`, `flate2 1.1.11`, `regex 1.13.2`, `tokio 1.55.0`, `tauri 2.13.1`, `tauri-build 2.8.1`, `windows-sys 0.101.0`, `oxc 0.161.0`), GitHub Actions SHA pins (`codeql-action 4.39.7`, `Swatinem/rust-cache`), and GeoIP `2026.12.23`.
- Add real Rust `cargo-llvm-cov` line coverage (`>85%` gate) in `native-ci.yml` published to GitHub Pages for live README Badge #2, and restore live semantic Badge #1 (`CI`) and Badge #3 (`Gitleaks`).
- Remove the push-branch `if:` skip condition from `gitleaks.yml` so secret scanning runs on every push.

## [0.40.0] - 2026-12-02

- Recover retained workflow results from older runs and verify the optional parser in CI (#138).
- Recover failed first-time Scrapling installs (R09), report typed isolated HTTP failures (R10), and use the native CLI presentation for `extract` and `support` (N01, #144).
- Wait for a valid, bounded readiness response before opening the dashboard (N02, #142).
- Replace the yanked SHA-2 release with `sha2` 0.11.3 and refresh the verified build inputs (N03, #143).
- Update Tauri to 2.13.0 (#137), `rustls` to 0.23.47, `http` to 1.6.0, `ipnet` to 2.12.3, `byteorder` to 1.5.1, `cc` to 1.12.0, `find-msvc-tools` to 0.1.16, and `pin-project-lite` to 0.2.19 where applicable. Keep the dashboard and browser-page WASM builds on the coordinated `wasm-bindgen` 0.2.129 family.
- Name the Linux desktop shell `Numera Browser`. The Windows shell remains `Numera Browser.exe`.
- Give GitHub up to 210 seconds to settle a CodeQL verdict. Signing still requires successful evidence for the exact source.

## [0.39.0] - 2026-12-02

- Integrate PRs #131, #134 and #135 and Dependabot updates #122 through #129.
- Close audit items R01 through R08. Keep detached cookie exports inside the allowed directory, use dot-free Scrapling generation IDs, and validate repair and rollback through the normal runtime loader. Delete workflows according to their mode, report aggregate fleet outcomes across CLI, HTTP and MCP, and use the prepared HTTPS relay in browser launch and options. Add bounded workflow result previews, JSON and CSV exports, typed failures, and explicit page selection.
- Upgrade Scrapling to 0.5.2. Use `RemoteSession` for Chromium-only `cdp_attach` and refuse it for Camoufox/Firefox. Support `SCRAPLING_EXECUTABLE_PATH`, resolve links against `<base href>` while skipping `file://`, and support adaptive selectors and XPath scalar results.
- Embed `desktop/ui/index.html` so WebView2 no longer opens on `ERR_FILE_NOT_FOUND`. Name the Windows desktop executable `Numera Browser.exe` and keep `numera` on Linux. Remove the tracked desktop `.cargo/config.toml` and keep static MSVC CRT linking in CI and xtask.
- Add a dashboard Help menu with project links and Donate addresses. The CLI, HTTP API and MCP expose the same support details.

## [0.38.1] - 2026-12-01

- Reject unsupported Camoufox profile writes from the CLI, MCP and HTTP batch endpoints before saving any profiles.

## [0.38.0] - 2026-11-28

- Pin Rust 1.100.1 for local builds and CI.
- Sync the native Windows titlebar with the dashboard theme. Stop selected windows in cancellable batches and report each failure.
- Verify TLS to HTTPS upstream proxies before sending proxy credentials. Reject unsupported Camoufox mobile settings and retain effective identity metadata across launches.
- Distinguish failed and incompatible signed-update checks from a current installation. Preserve workflow outcomes, including partial completion, cancellation and unknown results.
- Add the optional Scrapling extraction worker and its independent updater. Save extraction workflows and show persisted run history in the dashboard.
- Report the NCB-2 provider's actual state without bundling a Numera Core Browser executable or falling back to a legacy backend.

## [0.37.0] - 2026-11-26

- Build MSI, AppImage, DEB and portable desktop packages on the matching 64-bit
  Windows or Linux host. Publish a separate CLI-only archive for every target.
- Verify browser functionality, relocation and process ownership in CI. Record
  hosted timing and memory comparisons as diagnostic artifacts. Live Cloak runs
  when the vendor license is available; offline tests run regardless.
- Add the MCP HTTP bridge, shared Playwright/CDP commands, per-profile MAC and
  device names, proxy country flags, JSON and Netscape cookie export, and local
  workflows with actions across selected windows.
- Use the Rust/WASM Glimm dashboard and expose app and browser-core update
  preferences. Add `BrowserEngineProvider` as the extension point for future
  providers, including Numera Core Browser.
- Publish release packages through the protected `numera-signing` environment.
  The workflow verifies Authenticode, detached archive signatures and signed
  update metadata before publication.

- Select the Rust CLI, MCP, Axum API and native browser worker as the application
  runtime with Rust 1.100.0. Build the web dashboard from Rust/WASM and keep
  its 195 cases. Port all 3,418 backend/tooling source test identities and preserve the
  native inventories applicable to x86-64 Linux and Windows. Compile the real
  application and worker in CI for both platforms on every push and pull request.
- Port the current Camoufox font, media-device and speech-voice catalogs and
  seeded selection algorithms to Rust. Check their original data digests and
  360 frozen upstream draws in the existing browser-policy test. Preserve both
  branches of the source random-sampling algorithm and existing test identities.
- Preserve SDK evaluation integers, typed arrays, shared references and URL
  tuples; refuse non-finite/cyclic/non-JSON results instead of coercing them to
  null or text. Bound response encoding and reference expansion, retain ASCII
  wire escaping and source numeric formatting, and acknowledge encoding failure
  through the existing SDK error envelope. Existing tests gain 38 frozen source
  value/encoding cases and real-browser value assertions without new test IDs.
- Port Camoufox's pinned fpgen model sampling to Rust, with archive/member/data
  integrity checks, bounded Bayesian sampling and streaming value decoding.
  Extend the existing browser-policy checks with 18 frozen upstream posteriors,
  generation and model-tampering checks, preserving reported test counts. Native
  Camoufox preparation is exercised by policy and real-browser acceptance.
- Add a Rust SDK subprocess for Playwright/Patchright with bounded protocol I/O,
  cancellable stdin, persistent profiles, page identity policy, routes, mouse
  input, evaluation, full cookie objects and owned driver cleanup. Native builds
  package both executables after checking their independent Cargo records and
  matching compiled identities. Real-browser acceptance passes for Playwright
  1.64/1.65 and Patchright 1.64.1 without Python; vendor Node/SDK resources remain
  external. The native application is now selected by default; complete product
  distribution acceptance remains tied to current CI.
- Review CloakBrowser 0.7.2's Playwright compatibility cap and current Camoufox
  fingerprint-model/geometry changes. Update repository topics through the
  authorized saved GitHub profile, retaining language topics until cutover.
- Continue the native checkpoint on a separate Rust rewrite integration branch.
  Record the source test baseline, review current upstream browser releases and
  add automatic Linux, Windows and macOS native candidate builds. A Rust build
  tool verifies Cargo artifact provenance and compiled identity, then packages
  executable/source ZIPs with notices and SHA-256 checksums. These candidates
  do not complete runtime selection, test migration or desktop distributions.
- Pass the source archive destination to Git as an open file handle, preserving
  native Windows paths without Git's incompatible verbatim-path parsing.
- Give portable ZIP entries an explicit Unix creator format so Windows builds
  preserve executable and notice permissions when archives move between systems.
- Copy first-run files through bounded reads on Linux so filesystem copy offload
  cannot skip source access-time updates required by the original copy policy.
  Existing destination bytes and copytree metadata snapshots remain preserved.

- Begin a parity-gated native Rust domain library with source-generated identity,
  model, validation, conversion and vault fixtures; keep the current Python
  application selected until the complete migration is verified.
- Refresh Vite to 8.3.4, Lucide React to 1.55.0 and Node types to 26.6.5; share
  the bounded dashboard verification between manual maintenance and full CI.
  Native Windows/Linux Rust parity and source-fixture drift gates remain required.
  The library is not yet a replacement CLI or HTTP server.

- Couple the container's installed Playwright client to its bundled browser image;
  require an offline Chromium render and orderly cleanup, with sanitized run logs.
- Refresh dashboard, API, browser-wrapper and desktop dependencies, resolve the
  brace-expansion advisory, and align Node and Rust prerequisites with the current stack.

Three reviewed correctness fixes went in after 0.36.0, and the round of repairs
that reviewing them found. The shape they share: a check that read a label
instead of the thing the label described.

- Choose a profile's validation context by the value the caller declared, and
  refuse a declared container whose contents do not match that context as a
  domain error rather than routing it to the validator that permits the gap.
- Validate the **active persisted** vault descriptor on every recovery path,
  and read back what actually reached `config.json` instead of trusting the
  write that claimed to put it there.
- End a helper's processes and streams under one deadline, and when a straggler
  cannot be accounted for, retain it and say so by name - including when a
  bounded settle gives up because another caller held the lock for the whole
  budget.
- Say which category a rejected ownership record fell into as well as what was
  wrong with it, so a caller matching on the category still recognises the
  refusal a person now has enough detail to debug.
- Import a vendor profile whose timezone arrives nested under `id`. Everything
  else unreadable is still refused by name.
- Announce a field's label once. A labelled group around a labelled control
  gave assistive technology two names for one field; the group is named only
  when no control inside it took the name.
- Mark what the engine generates rather than presenting it as something the
  operator entered, and offer each country once.
- Refuse a fractional count in a flat profile edit - `cores`, `seed`, camera,
  microphone, speaker and touch counts, and memory outside 0.25/0.5 - instead of
  accepting it and storing a truncated number. The API, the batch and import
  routes and the dashboard store all read the rule from the model's field policy.
- Refuse an integer too long to print with the ordinary write refusal rather
  than a conversion error raised while formatting the message.
- Treat only "no such process" as proof that a process group is gone; any other
  probe error keeps the browser owned instead of reporting it stopped.
- Tie a data lock to the thread that holds it, so another thread can no longer
  pass as the owner of a transaction and replace the whole config underneath
  it; one `NUMERA_LOCK_TIMEOUT` deadline now covers waiting on another thread
  and another process, and an invalid value falls back to the default.
- Dependencies: Tauri 2.11.6 (security fixes), lucide-react 1.47.0, and dev tooling (vitest 5.0.1, eslint 10.11.0,
  jsdom 30.1.1).
- Report what a health action actually did instead of only that it ran.
- Reach every section from the command palette, and drop the sidebar entry that
  had no screen behind it.
- Let a registered self-hosted Windows runner take the Windows jobs, so the
  platform gate is a deliberate run rather than a permanently red check.
- Split `proctree` into the tree itself, the Windows job-object layer
  (`winjob`) and the POSIX group and terminal layer (`posix_session`). Behaviour
  is unchanged and every name is still reached through `proctree`; the file was
  1016 lines, which is past the point where anything can be added to it safely.

## Older releases

- [0.36.0 through 0.27.0](docs/changelog/0.36.0-to-0.27.0.md)
- [0.26.0 through 0.19.1](docs/changelog/0.26.0-to-0.19.1.md)
- [0.19.0 through 0.13.0](docs/changelog/0.19.0-to-0.13.0.md)
- [0.12.0 through 0.5.0](docs/changelog/0.12.0-to-0.5.0.md)
- [0.4.0 through 0.1.0](docs/changelog/0.4.0-to-0.1.0.md)
