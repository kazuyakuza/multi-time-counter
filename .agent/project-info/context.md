# Context

## Current Work Focus

Wave 0 (Foundation & Container Build Harness) is **implemented and validated**
(2026-12-09, Critical Workflow session): Cargo skeleton, Docker harness,
dev-checks script, end-to-end container validation (`ALL CHECKS PASSED`, exit 0),
and build documentation. Next: Wave 1 (domain model + persistence).

## Recent Changes

- Wave 0 executed on branch `feat/wave0-foundation-build-harness` (merged to `main`
  at workflow end; see git log). All 5 TODO tasks marked `[DONE]`.
- Created: `Cargo.toml` (tempusdeck 0.1.0, edition 2021; eframe 0.31.1, egui 0.31.1,
  rusqlite 0.37.0 bundled), `Cargo.lock` (tracked), `src/main.rs` (minimal
  TempusDeck placeholder window, compile/GUI-chain validation only — full shell is
  Wave 2), `Dockerfile`, `docker-compose.yml` (named volume `tempusdeck-target`,
  `CARGO_TARGET_DIR=/cargo-target`), `scripts/dev-checks.sh`, `.gitattributes`
  (`*.sh text eol=lf`), `docs/build.md`, plus `.gitignore` `target/` line.
- **Toolchain decision change (user-approved, 2026-12-09):** the original
  "pinned Rust 1.82" premise was abandoned after cargo 1.82's non-MSRV-aware
  resolver kept pulling edition-2024 transitive crates (calloop, calloop-wayland-source,
  idna_adapter, getrandom; even a `rust-version = "1.82"` + cargo 1.84
  MSRV-aware regeneration failed). Final state: Dockerfile base
  `rust:1.99.1-bookworm` (img-scroller parity), edition 2021 kept, deps unchanged,
  lockfile regenerated fresh. Details: `.kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md` §13.
- Validation: harness run passed (`PASS fmt-check/check/test/clippy`,
  `ALL CHECKS PASSED`, exit 0; log under `logs/checks/`). Image contains
  rustfmt, clippy, MinGW-w64 x86_64 (objdump 2.40 verified), `x86_64-pc-windows-gnu` target.
- README updated (modern toolchain pin, build guide link, Wave 0 status);
  `.agent/project-structure.md` and `tech.md` updated accordingly.
- Definition session artifacts (earlier): wave TODO files, MIT LICENSE, empty
  `CHANGELOG.md` (entries start only at MVP v1.0.0), product/architecture/tech docs.

## Immediate Next Steps

1. Start a NEW chat session and run the Critical Workflow on the next undone wave
   TODO file: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md`.
2. Process waves strictly in order (each wave depends on the previous ones).
3. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
4. Each wave runs on its own `feat/<name>` branch.

## Environment Facts

- Host: Windows; NO Rust/Cargo on host. All Rust/Cargo work happens in a Docker
  container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).
- VM share path: `/multi-time-counter`. Container pin: `rust:1.99.1-bookworm`
  (modern base; img-scroller-style) + rustfmt + clippy + MinGW-w64 x86_64 +
  `x86_64-pc-windows-gnu` target.
- VM share is a VirtualBox vboxsf mount owned `root:vboxsf` (gid 103), mode 770:
  Docker containers must run as root (compose service sets no `user:`); a
  non-root `-u uid:gid` pair cannot read the share.
- Reference projects: `C:\repo\img-scroller\` (egui + same container harness,
  including `scripts/dev-checks.sh` and `scripts/build-windows.sh` patterns) and
  [rust-youtube-streamer](https://github.com/kazuyakuza/rust-youtube-streamer) README
  build sections.
