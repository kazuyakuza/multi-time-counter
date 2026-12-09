# Global Plan — Wave 0: Foundation & Container Build Harness

> Source TODO: `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`
> Date: 2026-12-09
> Format: Pattern C (`# Title` → `## Tasks` → `### Heading`) — 5 tasks, each with its own 4.1–4.6 cycle.

## Context & Environment (pre-analysis, applies to all tasks)

- Host: Windows, NO Rust/Cargo on host. Git runs on host only.
- All Rust/Cargo commands run inside a Docker container on the Alpine VM (`alpine-vm` MCP):
  call `vm_status` first (verified running & SSH-reachable), then run commands (allowlisted
  prefixes only: docker, sh, ls, cat, ps, df, free, uname, pwd, whoami).
- VM share path: `/multi-time-counter` (mirrors this repo — files edited on the host appear on the VM).
- MCP output may miss cargo stderr; the **exit code is authoritative**.
- Reference harness: `C:\repo\img-scroller\` (`Dockerfile`, `docker-compose.yml`,
  `scripts/dev-checks.sh`, `docs/build.md`) — read and adapt, do not copy blindly.
- Toolchain pin: Rust **1.82** (edition 2021 pinned; edition 2024 not supported).
- MVP milestone: v1.0.0 (Wave 6). No changelog entries until then.
- Repo state: `main` clean, up to date with `origin/main`; implementation not started.

## Global technical & architecture decisions

1. **Branch**: `feat/wave0-foundation-build-harness` off `main` (step 2 only).
2. **Version**: package is created in Task 1 at `0.1.0` per TODO; step 3 (Version Update)
   is a no-op (nothing to increment yet).
3. **Dependency selection (Task 1)**: eframe/egui — latest versions whose MSRV is
   ≤ 1.82, verified via Context7/docs during 4.1b (egui raised MSRV over time; do not
   guess). `rusqlite` with `bundled` feature (validates the C toolchain in container).
4. **Container pin**: `Dockerfile` based on `rust:1.82` (prefer the `-bookworm` Debian
   variant of that tag, matching the reference pattern; apt toolchain installs need Debian).
5. **Build artifacts** live in a Docker named volume via `CARGO_TARGET_DIR` — no
   `target/` in the repo (already gitignored anyway as belt-and-braces).
6. **Scripts line endings**: `.gitattributes` pins `*.sh text eol=lf`; dev-checks.sh must
   be authored with LF on the host and committed LF.
7. **dev-checks.sh** is modeled on the img-scroller script but reduced to the TODO spec:
   no FORCE_FAIL hook (not requested in Wave 0 TODO).
8. **Docs**: `docs/build.md` modeled on `C:\repo\img-scroller\docs\build.md`, adapted to
   this project's paths/names.
9. **Front-end relatedness**: Task 1 touches egui/eframe code → marked front-end related
   (4.1a + 4.5a apply). Tasks 2–5 are infra/docs → non-front-end (4.1b/4.5b only).

## Execution map (each step = one `task` invocation)

- Step 2: Git Feature Branch Setup (`feat/wave0-foundation-build-harness`) => implementer
- Step 3: Version Update (no-op: no existing version file) => implementer
- Task 1: 4.1a Front-end Spec (minimal placeholder window) => frontend-specialist
- Task 1: 4.1b Analysis & Implementation Plan => architector
- Task 1: 4.2 Implementation => implementer
- Task 1: 4.3 Code Review & Simplification => code-reviewer + code-simplifier; fixes => implementer
- Task 1: 4.4 Documentation => docs-specialist
- Task 1: 4.5a Front-end Verification => frontend-specialist
- Task 1: 4.5b Overall Plan Adherence => architector
- Task 1: 4.6 Task Completion (`[DONE]`) => implementer
- Task 2: 4.1b Implementation Plan => architector
- Task 2: 4.2 Implementation => implementer
- Task 2: 4.3 Code Review & Simplification => code-reviewer + code-simplifier; fixes => implementer
- Task 2: 4.4 Documentation => docs-specialist
- Task 2: 4.5b Overall Plan Adherence => architector
- Task 2: 4.6 Task Completion => implementer
- Task 3: 4.1b Implementation Plan => architector
- Task 3: 4.2 Implementation => implementer
- Task 3: 4.3 Code Review & Simplification => code-reviewer + code-simplifier; fixes => implementer
- Task 3: 4.4 Documentation => docs-specialist
- Task 3: 4.5b Overall Plan Adherence => architector
- Task 3: 4.6 Task Completion => implementer
- Task 4: 4.1b Implementation Plan => architector
- Task 4: 4.2 Implementation (container build + harness run via alpine-vm MCP) => implementer
- Task 4: 4.3 Code Review & Simplification => code-reviewer + code-simplifier; fixes => implementer
- Task 4: 4.4 Documentation => docs-specialist
- Task 4: 4.5b Overall Plan Adherence => architector
- Task 4: 4.6 Task Completion => implementer
- Task 5: 4.1b Implementation Plan => architector
- Task 5: 4.2 Implementation => implementer
- Task 5: 4.3 Code Review & Simplification => code-reviewer + code-simplifier; fixes => implementer
- Task 5: 4.4 Documentation => docs-specialist
- Task 5: 4.5b Overall Plan Adherence => architector
- Task 5: 4.6 Task Completion => implementer
- Step 5: TODO File Completion (rename `-DONE`, cleanup, merge to `main`, push `origin` only) => implementer
- Step 6: Finish (summary + next-TODO handoff text)

## Per-task pre-analysis

### Task 1 — Cargo project skeleton and initial version (front-end related)

- `Cargo.toml`: name `tempusdeck`, version `0.1.0`, edition `2021`.
- Deps: `eframe` + `egui` at latest MSRV-compatible-with-1.82 versions (verify via
  Context7 during 4.1b); `rusqlite` with `bundled` (C build validation).
- `src/main.rs`: minimal eframe app, "TempusDeck" placeholder window — compile/GUI-chain
  validation only (full shell = Wave 2). Keep it tiny and idiomatic.
- Track `Cargo.lock` in git (it is not in current `.gitignore`; confirm).
- Git: feature branch (step 2) restricted to branch setup; commits on the branch.
- Architecture decision for 4.1b: exact eframe/egui version pin + minimal app code shape.

### Task 2 — Docker build harness

- `Dockerfile` (repo root): base `rust:1.82[-bookworm]`; `rustup component add rustfmt clippy`;
  apt `gcc-mingw-w64-x86-64` (provides `x86_64-w64-mingw32-gcc` + `x86_64-w64-mingw32-objdump`);
  `rustup target add x86_64-pc-windows-gnu`. NO i686/zip/nsis (Wave 6/7 scope).
- `docker-compose.yml`: service `rust`; image `tempusdeck-rust:latest`; build context `.`;
  `working_dir: /multi-time-counter`; volume `/multi-time-counter:/multi-time-counter`;
  named volume `tempusdeck-target` mounted at `/cargo-target`; env `CARGO_TARGET_DIR=/cargo-target`.
- `.gitignore`: verify coverage for `target/` (optional; CARGO_TARGET_DIR keeps it out of the
  tree) and `dist/`/`logs/` (already covered). Add `target/` defensively.
- Git handling / branch switch restricted to step 2; commits allowed on the feature branch.

### Task 3 — Dev-checks harness script

- `scripts/dev-checks.sh` (POSIX sh, LF): fixed order `cargo fmt --check`,
  `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`;
  every check runs even if earlier ones fail; per-check line
  `PASS|FAIL <name> exit=<code> (<n> s)`; final `ALL CHECKS PASSED` / `N CHECK(S) FAILED`;
  UTC-timestamped log under `logs/checks/`; never modifies source files.
- Model directly on img-scroller `dev-checks.sh` minus the FORCE_FAIL hook.
- `.gitattributes`: `*.sh text eol=lf`; verify script committed with LF (host must author LF;
  `git add --renormalize`/attributes handle it; verify via `git show`/`file` in container if needed).

### Task 4 — Validate harness end-to-end in container (alpine-vm MCP)

- `vm_status` first; then on the VM:
  - `docker compose -f /multi-time-counter/docker-compose.yml build rust`
  - `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
- Success criterion: final `ALL CHECKS PASSED`, script exit 0 (exit code authoritative;
  missing stderr is NOT failure). On failure: capture combined output, fix, re-run.
- No source changes expected beyond what fixes demand; commit any fixes with rationale.

### Task 5 — Build documentation

- Create `docs/build.md` modeled on `C:\repo\img-scroller\docs\build.md`, adapted:
  prerequisites (VM share `/multi-time-counter`, Docker only on VM, alpine-vm MCP usage),
  one-time image build, dev-checks invocation + output semantics, per-check fallback
  commands, validation stance (container-only; Windows runtime is operator-run),
  lockfile policy, LF note. No FORCE_FAIL section (hook not implemented in Wave 0).
- Update `README.md` build section (link to `docs/build.md`).
- Update `.agent/project-structure.md` (new files: Cargo.toml/lock, src/main.rs, Dockerfile,
  docker-compose.yml, scripts/dev-checks.sh, .gitattributes, docs/build.md).
- Docs files may exceed 100 lines → add TOC if so.

## Risks & guardrails

- egui/eframe MSRV vs Rust 1.82 → resolve in 4.1b via Context7 before implementation.
- CRLF on Windows host breaking `sh` in container → `.gitattributes` + LF authoring (Task 3).
- rusqlite bundled needs a C compiler → validated by container build (Task 1 check, Tasks 2/4).
- Windows GUI can never run in container → validation stance: container-only checks; runtime
  is operator-run on Windows (documented in Task 5).
- Never push to remotes other than `origin` (Git Remote Safety).
