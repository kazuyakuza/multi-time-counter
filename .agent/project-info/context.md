# Context

## Current Work Focus

Project definition session (2026-12-09): global planning complete. The 7 wave TODO
files (Wave 0 … Wave 6) define the full implementation path. **Implementation has
NOT started.**

## Recent Changes

- `brief.md` finalized (TempusDeck scope) and committed (`e442e7a`).
- Definition session commits on `main`: `75fca8f` (project info, MIT license, empty changelog, README), `20256b7` (wave plan + session records), `f167c7e` (session TODO marked DONE). Not pushed to `origin` yet.
- Template remnants removed: old CHANGELOG.md, TBD, src/.gitkeep.
- alpine-vm MCP server registered in `.opencode/opencode.json`.
- Definition artifacts created: MIT LICENSE (2026 kazuyakuza), empty `CHANGELOG.md`
  (Keep a Changelog; entries start only at MVP v1.0.0), `product.md`,
  `architecture.md` (planning draft), `tech.md`, rewritten `README.md`.
- Wave TODO files created in `.agent/todos/20261209/`:
  - `20261209-todo-2-wave0-foundation-build-harness.md`
  - `20261209-todo-3-wave1-domain-model-persistence.md`
  - `20261209-todo-4-wave2-app-shell-tabs.md`
  - `20261209-todo-5-wave3-timer-lifecycle-ui.md`
  - `20261209-todo-6-wave4-persistence-recovery.md`
  - `20261209-todo-7-wave5-settings-hourly-rate.md`
  - `20261209-todo-8-wave6-release-packaging.md`

## Immediate Next Steps

1. Start a NEW chat session and run the Critical Workflow on the first undone wave
   TODO file: `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`.
2. Process waves strictly in order (each wave depends on the previous ones).
3. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
4. Each wave runs on its own `feat/<name>` branch; the definition session committed
   directly on `main`.

## Environment Facts

- Host: Windows; NO Rust/Cargo on host. All Rust/Cargo work happens in a Docker
  container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).
- VM share path: `/multi-time-counter`. Container pin: `rust:1.82` + rustfmt + clippy
  + MinGW-w64 x86_64 + `x86_64-pc-windows-gnu` target (Wave 0).
- Reference projects: `C:\repo\img-scroller\` (egui + same container harness,
  including `scripts/dev-checks.sh` and `scripts/build-windows.sh` patterns) and
  [rust-youtube-streamer](https://github.com/kazuyakuza/rust-youtube-streamer) README
  build sections.
