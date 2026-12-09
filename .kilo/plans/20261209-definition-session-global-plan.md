# Global Plan — 2026-12-09 Definition Session (No App Implementation)

Source TODO: `.agent/todos/20261209/20261209-todo-1.md`
Constraint: this session produces DEFINITION artifacts only. No app code, no wave execution.
Approved decisions (user, 2026-12-09):
- MVP = full brief core requirements (changelog unlocks at working MVP = v1.0.0).
- 7 waves (Wave 0 … Wave 6), one TODO file per wave.
- MIT license, `Copyright (c) 2026 kazuyakuza`.
- `CHANGELOG.md` root, Keep a Changelog format, empty `[Unreleased]` until MVP.
- Rust container pin: `rust:1.82` (+ rustfmt, clippy, MinGW-w64 x86_64 GNU, `x86_64-pc-windows-gnu` target).
- Git: definition changes commit directly on `main`; each future wave gets its own `feat/<name>` branch.

## Pre-analysis (global)

- Repo state: template repo with TempusDeck brief applied; unstaged changes pending (brief.md, deleted template CHANGELOG/TBD/gitkeep files, opencode.json MCP config). Branch: `main`; remotes: `origin` (push target), `base-project` (fetch-only, never push).
- No Rust toolchain on host; all future build/check work happens in a Linux Docker container on the Alpine VM via the `alpine-vm` MCP (vm_status → docker compose commands). This constraint must be embedded in every wave TODO file and in `tech.md`.
- Reference harness (verified in `C:\repo\img-scroller\`): `docker-compose.yml` + `Dockerfile` (rust:1.82) + `scripts/dev-checks.sh` (fmt/check/test/clippy, PASS|FAIL lines, logs under `logs/checks/`) + `scripts/build-windows.sh` (MinGW cross → `dist/`) + `docs/build.md` / `docs/build-windows.md`. `.gitattributes` pins `*.sh text eol=lf`.
- Project info: `brief.md` + `instructions.md` exist; `product.md`, `architecture.md`, `tech.md`, `context.md` are missing → created in Task 2 (planner-owned markdown).
- Front-end related tasks in THIS session: none (no UI code; egui spec/verification cycles belong to future wave sessions, where Wave 2/3/5 tasks are front-end related).

## Task → cycle mapping

Tasks 2–5 are grouped into one execution cycle (short, related, planner-owned markdown/simple file authoring). Task 1 and Tasks 6–7 get their own cycles.

- Step 2: Git Feature Branch Setup (commit pending changes on `main`) => implementer
- Step 3: Version Update — N/A (no version file yet; initial 0.1.0 lands in Wave 0)
- Task 1 (git setup): covered by Step 2 above; verify commit, done.
- Tasks 2–5 (project-info files, MIT LICENSE, CHANGELOG.md structure, README update):
  - 4.1b Implementation Plan => planner-internal (planner-owned markdown authoring; plan = this file + approved decisions)
  - 4.2 Authoring => planner (LICENSE/CHANGELOG/README/project-info are planner-owned artifacts per markdown-generation-rule)
  - 4.3 Review => code-reviewer (consistency vs brief.md + approved decisions)
  - 4.4 Documentation => n/a (these artifacts ARE documentation)
  - 4.5 Verification => architector (adherence to TODO + decisions)
  - 4.6 Completion => mark [DONE], commit
- Tasks 6–7 (7 wave TODO files + structure map + final commit):
  - 4.1b plan => planner-internal (decisions already locked)
  - 4.2 authoring => planner (TODO files are planner-owned)
  - 4.3 review => code-reviewer (wave coverage vs brief.md core requirements — every core requirement must map to exactly one wave; Alpine-VM context present in every wave file)
  - 4.5 verification => architector (wave ordering/dependency check)
  - 4.6 completion => mark [DONE], commit
- Step 5: TODO File Completion => implementer (rename session TODO with `-DONE`, verify commits; NO push unless user asks)

## Execution order

1. Step 2 (git setup, Task 1)
2. Tasks 2–5 cycle
3. Tasks 6–7 cycle
4. Step 5 completion

## Hard boundaries

- No Rust/Cargo code is written or executed in this session.
- CHANGELOG.md stays empty (header + `[Unreleased]` note only).
- No version file created (Cargo.toml arrives in Wave 0).
- No pushes; `base-project` remote is never a push target.
