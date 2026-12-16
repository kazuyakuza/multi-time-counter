# Tech

## Stack

- **Language**: Rust (toolchain pinned at **1.99.1** via the `rust:1.99.1-bookworm` base image inside the container; img-scroller-style pin; edition 2021 kept).
- **GUI**: [egui](https://github.com/emilk/egui) (immediate mode, pure Rust) — single
  native Windows executable, no web stack.
- **Persistence**: SQLite via `rusqlite` (bundled feature; no external SQLite install).
- **Target platform**: Windows desktop only (v1). Development runs on a Windows host;
  all Rust compilation happens in a Linux container.

Decision (2026-12-09): the 1.82 toolchain pin was dropped after repeated MSRV resolution failures on the Cargo 1.82 resolver (transitive crates requiring edition 2024), and the user approved a modern img-scroller-style base image, `rust:1.99.1-bookworm`; details are in `.kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md` section 13.

## Build Environment (CRITICAL — Docker via Alpine VM)

All Rust/Cargo commands execute **inside a Linux Docker container on the Alpine VM**.
The host machine that runs the AI agents does **NOT** need Rust or Cargo installed.

Prerequisites:
- Alpine VM running, with the project shared at `/multi-time-counter` on the VM.
- Docker with the Compose plugin available ONLY on the VM.
- AI agents access the VM through the `alpine-vm` MCP: call `vm_status` first, then run commands (only allowlisted prefixes: docker, sh, ls, cat, ps, df, free, uname, pwd, whoami).

Harness (created in Wave 0, modeled on `C:\repo\img-scroller\`):
- `docker-compose.yml` + `Dockerfile` — image `rust:1.99.1-bookworm` with `rustfmt`, `clippy`,
  MinGW-w64 x86_64 GNU toolchain and the `x86_64-pc-windows-gnu` target.
- `scripts/dev-checks.sh` — `cargo fmt --check`, `cargo check --locked`,
  `cargo test --locked`, `cargo clippy --locked -- -D warnings`; one
  `PASS|FAIL <name>` line per check plus a summary; logs under `logs/checks/`.
- Build artifacts redirected to a Docker named volume via `CARGO_TARGET_DIR`
  (no `target/` in the project root); `Cargo.lock` is tracked.
- `.gitattributes` pins `*.sh text eol=lf` (scripts must reach the container with LF).
- Windows `.exe` cross-builds inside the container (`x86_64-pc-windows-gnu`,
  MinGW-w64) in Wave 6 — see reference docs `C:\repo\img-scroller\docs\build.md`
  and `docs\build-windows.md`, and the
  [`rust-youtube-streamer` README](https://github.com/kazuyakuza/rust-youtube-streamer)
  sections "Build Checks (Docker via Alpine VM)" and "Release Build (Windows .exe)".

MCP notes: cargo's stderr may not appear in captured VM output — the command **exit
code is the authoritative success evidence**.

## Validation Stance

Validation is container-only (compiler, formatter, linter, tests). The Windows GUI
runtime can never run inside the container; runtime/GUI validation of a produced
`.exe` is an operator-run step on a real Windows machine.

## Dependency Policy

- Dependencies are added only when a wave plan requires them (per-wave decision,
  documented in the wave plan).
- `Cargo.lock` is tracked in git; every cargo invocation in the harness uses
  `--locked`; dependency changes must land together with the regenerated lockfile.
- No global tool installs on any host (`never-global-installs` rule).

## Development Setup

- Git only on the host; see `docs/how-to-set-up-git.md`.
- AI agents: `AGENTS.md`, `.agent/WORKFLOWS.md`, `.agent/RULES.md`.

## Versioning

- The app version starts at 0.1.0 (Wave 0); the MVP milestone is **1.0.0**.
- **Between-waves bump policy**: the version is bumped at the completion of each
  wave/batch per semver (patch for fixes, minor for features, major for breaking)
  — do NOT wait for the MVP 1.0.0 to print a 0.x.y version. The displayed/printed
  version always comes from the Cargo package version (`Cargo.toml` `version`,
  read via `env!("CARGO_PKG_VERSION")`), so version displays exist before 1.0.0.
- Applied so far: 0.1.0 → 0.2.0 → **0.3.0** at the 2026-12-14 operator feedback batch
  (commit `fbfa229`) and the 2026-12-15 Wave 4 persistence/recovery batch.
- `CHANGELOG.md` stays with an empty reserved `[Unreleased]` until the working
  MVP (v1.0.0) per the Wave 6 TODO; between-waves bumps do NOT add changelog
  entries.
