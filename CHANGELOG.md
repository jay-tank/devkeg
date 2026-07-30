# Changelog

All notable changes to Devkeg are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/). Versioning: [SemVer](https://semver.org/).

## [0.1.0] - 2026-07-27
### Added
- Real-data desktop app: `list_tools` reports the machine's actual tools (17-tool registry:
  python, node, go, rust, bun, deno, pnpm, yarn, docker, kubectl, helm, terraform, awscli, git,
  jq, make, curl); on-demand `check_update`; install/update/uninstall with verification.
- Premium dashboard UI (sidebar, dashboard, packages table, details drawer, ⌘K, dark/light) wired
  to real backend data in-app; a rich demo dataset is shown only in the browser web-preview.
- Packaging: `.deb` + AppImage (glibc 2.34, registry bundled as a resource); CI + release workflows
  (pinned action SHAs, release builds on ubuntu-22.04). MIT LICENSE.
### Fixed (adversarial bug-hunt pass)
- Registry path now resolves at runtime (was compile-time → packaged builds were dead on arrival).
- Removed hardcoded personal email from the UI; theme flash; broken animation effect; palette/drawer
  focus + wired actions; unsound `is_root` (now `geteuid`); mise-aware install verification;
  `parse_version` (go-style); registry robustness; WCAG contrast; reduced-motion; a11y.
- 59 backend tests, frontend svelte-check 0/0.

## [Unreleased]
### Added
- **Environment Profiles** — one-click role toolchains (Frontend, Backend, DevOps, AI/ML, Data) via a
  bundled `profiles.toml`; `list_profiles` + `install_profile` reuse the verified install path. New
  Profiles page in the UI + sidebar entry.
- **Bulk Actions** — install/update/uninstall multiple selected tools at once (`bulk_action`), wiring
  the packages table's multi-select bar to the real backend. 74 backend tests (+9), svelte-check 0/0.
- **Export / Import Environment** — capture your installed toolchain as a portable TOML manifest
  (`export_env`) and replay it on another machine (`import_env`, reusing the verified install path).
  UI: Export (view/copy/download `devkeg-env.toml`) + Import (paste manifest → run installs) modals.
  65 backend tests (+6), svelte-check 0/0.
### Fixed
- **CI/release workflows** pointed at a non-existent `devkeg/` subdirectory (the repo root *is* the app),
  so every Action failed. Made both workflows repo-root-relative; CI now runs on ubuntu-22.04.

### Changed
- Named the product **Devkeg** (2026-07-15), replacing the working title "DevForge" (crowded/unclaimable). Namespace verified clear across domains + GitHub/npm/PyPI.

### Added
- **P1 CI & Packaging implemented (2026-07-27)** — Tauri bundler configured for `.deb` + AppImage;
  built `devkeg_0.1.0_amd64.deb` (4 MB) and `devkeg_0.1.0_amd64.AppImage` (75 MB) in-container.
  Added GitHub Actions `ci.yml` (build + test on push/PR) and `release.yml` (build bundles + publish
  on tag `v*`), both with `xdg-utils` for the AppImage step. **All three build plans complete** —
  Devkeg is ready to tag v0.1.0 after the repo is pushed to GitHub.
- **P1 Operations implemented (2026-07-16)** — `BackendAdapter` trait with **Mise** + **Distro**
  adapters (pkexec-when-not-root privilege policy), a run-and-**verify** operations layer, env-change
  preview (user-space-first), and Tauri commands `install_tool`/`update_tool`/`uninstall_tool`/
  `refresh_tool`/`preview_env`. UI gained action buttons, an activity log, and an env-preview confirm.
  38 unit tests pass; a gated real integration test installs→resolves→uninstalls `jq` via mise.
- **P1 Foundation implemented (2026-07-15)** — Tauri v2 + SvelteKit app scaffolded; Rust core:
  model types, `CommandRunner` (mock/real), OS-release/arch detection, TOML tool registry,
  version parsing + tool detection, and the `list_tools` command; SvelteKit UI listing tools
  with status badges. 18 unit/integration tests passing; release binary builds (~14 MB).
  Built and verified inside an Ubuntu container (host untouched). Stack decision locked: **Tauri**.
- Initial product concept, vision, and phased roadmap.
- Architecture direction: orchestration layer over proven backends (mise / distro / official).
- Docs: overview, architecture, roadmap, planning, api, setup.
