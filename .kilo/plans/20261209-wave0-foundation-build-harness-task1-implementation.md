# Implementation Plan — Wave 0, Task 1: Cargo Project Skeleton and Placeholder Window

> Workflow step: 4.1b (analysis & implementation plan) for Task 1 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`
> Inputs: front-end spec `.kilo/plans/20261209-wave0-foundation-build-harness-task1-frontend-spec.md` (4.1a),
> global plan `.kilo/plans/20261209-wave0-foundation-build-harness.md` (Task 1 section).
> Date: 2026-12-09. Target implementer: JUNIOR (50% restriction) — all structural decisions are fixed here.
> Branch: `feat/wave0-foundation-build-harness` (already exists and is checked out; do NOT create or switch branches).

## 0. Decisions (fixed — do not re-decide)

| # | Decision | Value | Evidence |
|---|---|---|---|
| D1 | eframe version | `0.31.1` (only the `0.31` line; no `0.31.2` exists) | crates.io: eframe 0.31.1 `rust_version = "1.81"`, `edition = "2021"`. eframe 0.31.0 `rust_version = "1.81"`. eframe 0.32.0 `rust_version = "1.85"`, `edition = "2024"` → **rejected** (needs Rust 1.85+). eframe 0.30.0 `rust_version = "1.80"` (older; not chosen). |
| D2 | egui version | `0.31.1` (same release line as eframe) | crates.io: egui 0.31.1 `rust_version = "1.81"`, `edition = "2021"`. Direct deps of eframe 0.31.1 checked: egui-winit 0.31.1 `1.81`, egui_glow 0.31.1 `1.81`. |
| D3 | eframe `App` API | `fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame)` (Variant A of 4.1a §6) | docs.rs `eframe 0.31.1` `trait App`: "Required Methods: `update`", signature `fn update(&mut self, ctx: &Context, frame: &mut Frame)`. Context7 `/emilk/egui` (v0.31.1 source) confirms the 0.31 line. |
| D4 | rusqlite version | `0.37.0`, feature `bundled` | crates.io: rusqlite 0.37.0 is latest stable line; `rust_version` **not declared** (null). Upstream `Cargo.toml` v0.37.0: `edition = "2021"`; direct deps: `hashlink = "0.10"` (crates.io `rust_version = "1.65"`), `bitflags 2.6`, `fallible-iterator`, `fallible-streaming-iterator`, `smallvec 1.6.1`; `libsqlite3-sys = 0.35.0` (no declared MSRV). README v0.37.0: `bundled` compiles SQLite 3.50.2 from source via the `cc` crate (validates the C toolchain in the container). |
| D5 | Edition | `2021` | 4.1a §2; edition 2024 needs Rust 1.85+. |
| D6 | Cargo.lock | generated once with `cargo generate-lockfile` inside a one-off `rust:1.82-bookworm` container on the VM (see §4.4); committed | TODO Task 1 requires it committed; `.gitignore` has no `Cargo.lock` rule (verified). |
| D7 | Compile validation in Task 1 | **Deferred to Task 4.** Task 1 runs NO `cargo check/build/test/clippy/fmt`. The only cargo invocation is `generate-lockfile` (resolution, no compile). | No Dockerfile/compose exists until Task 2. See §5 (sequencing decision). |

### MSRV evidence and known limitation (must be read)

- Cargo **1.82** has NO MSRV-aware resolver: `resolver.incompatible-rust-versions = "fallback"` is only respected from Cargo 1.84 (Context7 `/rust-lang/cargo`, config reference). Therefore `generate-lockfile` on 1.82 may select the newest transitive crates even when they declare `rust-version > 1.82` or use edition 2024 (which 1.82 cannot parse).
- Consequence: `cargo check --locked` in Task 4 is the real MSRV gate. If Task 4 fails with `requires rustc 1.8x` or `edition2024`, fix belongs to Task 4 (`cargo update -p <crate> --precise <older>` run inside the container, then re-lock). **Task 1 does not attempt to pre-resolve this.**
- rusqlite has no declared `rust-version`; its declared direct deps are ≤1.65 (hashlink). Treat as "unverified until Task 4 compile".

## 1. Preconditions (implementer checks; stop and report if any fails)

1. `git -C C:\repo\multi-time-counter branch --show-current` → must print `feat/wave0-foundation-build-harness`.
2. `git -C C:\repo\multi-time-counter status --short` → expected exactly one untracked file: `?? .kilo/plans/20261209-wave0-foundation-build-harness-task1-frontend-spec.md`. Note: this implementation plan file (`.kilo/plans/20261209-wave0-foundation-build-harness-task1-implementation.md`) will also be untracked after 4.1b; that is expected. Anything else → stop and report.
3. `Cargo.toml`, `Cargo.lock`, `src/` must NOT yet exist on the host: check with `read` on `C:\repo\multi-time-counter\Cargo.toml` (expect "not found"). `src/` currently absent (project-structure.md confirms).
4. Call `alpine-vm_vm_status` → must report running and SSH reachable. Stop if not.

## 2. Step A — Commit the planning artifacts (before any code)

Purpose: keep the 4.1a spec and this 4.1b plan in history before implementation.

1. Stage only the two plan files (explicit paths, no `git add .`):
   - `git -C C:\repo\multi-time-counter add .kilo/plans/20261209-wave0-foundation-build-harness-task1-frontend-spec.md .kilo/plans/20261209-wave0-foundation-build-harness-task1-implementation.md`
2. Confirm with `git -C C:\repo\multi-time-counter status --short` that only these two lines are staged (`A `).
3. Commit: `git -C C:\repo\multi-time-counter commit -m "docs: add Wave 0 Task 1 front-end spec and implementation plan"`
4. Do not push.

## 3. Step B — Write the code files (Task 4.2 scope)

### 3.1 Create `C:\repo\multi-time-counter\Cargo.toml`

Exact content (real newlines, LF or CRLF are both acceptable; no other tables):

```toml
[package]
name = "tempusdeck"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31.1"
egui = "0.31.1"
rusqlite = { version = "0.37.0", features = ["bundled"] }
```

Rules: no `[profile.*]`, no `[workspace]`, no `rust-version` key (that would change §4 of the spec), no `default-features = false`, no extra features.

### 3.2 Create `C:\repo\multi-time-counter\src\main.rs`

Create the `src` directory implicitly via the write of `src/main.rs`. Content contract (from 4.1a §5–§7; implement exactly this shape):

- Line 1: `use eframe::egui;` — the only `use`.
- `#[derive(Default)]` on `struct TempusDeckApp;` (unit struct, no fields).
- `impl TempusDeckApp { fn new(_cc: &eframe::CreationContext<'_>) -> Self { Self::default() } }` — private fn (no `pub`).
- `impl eframe::App for TempusDeckApp { fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) { egui::CentralPanel::default().show(ctx, |ui| { ui.heading("TempusDeck"); ui.label("Placeholder - full app shell arrives in Wave 2."); }); } }`
  - Write it multi-line in rustfmt style (rustfmt must produce no diff; see §6).
  - Body is exactly one `CentralPanel` with one heading and one label. No other widgets/layout/state.
- `fn main() -> eframe::Result` with:
  - `let native_options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("TempusDeck").with_inner_size([600.0, 400.0]), ..Default::default() };`
  - Tail expression: `eframe::run_native("TempusDeck", native_options, Box::new(|cc| Ok(Box::new(TempusDeckApp::new(cc)))))`
  - Implementer latitude: may name the options binding only (already named here). Nothing else.

Forbidden in this file: comments of any kind (no TODO, no doc comments, no commented code), `rusqlite` usage, modules, extra structs/fns, `pub`, `unwrap`, `println!`.

Rule compliance by construction: no conditionals (single-section rule), 0 nesting beyond closure bodies (depth ≤ 2), methods ≤ 5 lines, file ≈ 30 lines, 0 params beyond `&mut self`/`ctx`/`frame`/`cc`.

## 4. Step C — Generate and verify `Cargo.lock` (the only cargo invocation in Task 1)

### 4.1 Pre-check the VM has Docker and the share is mounted
- `alpine-vm_vm_run_command` with command `docker version --format {{.Server.Version}}` → exit 0 expected. If exit ≠ 0 → stop and report (do not install anything).
- `alpine-vm_vm_run_command` with command `ls /multi-time-counter` → must list `Cargo.toml`, `src`, `AGENTS.md`.

### 4.2 Generate the lockfile (resolution only, no compile)
- `alpine-vm_vm_run_command` with command (single `sh -c` string, no chaining outside `sh -c`):
  `sh -c "docker run --rm -u $(id -u):$(id -g) -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.82-bookworm cargo generate-lockfile"`
  - `timeoutMs`: 600000 (first image pull + index download).
- Exit code is authoritative. Non-zero → capture output, stop, report. Do not edit Cargo.toml to work around it.
- Do NOT add `--locked`, `--offline`, or `cargo update` in this step.

### 4.3 Verify lock content (host side, read-only)
- `read` `C:\repo\multi-time-counter\Cargo.lock`.
- Must contain a `[[package]]` entry `name = "eframe"` with `version = "0.31.1"`.
- Must contain `name = "egui"` `version = "0.31.1"`.
- Must contain `name = "rusqlite"` `version = "0.37.0"` and `name = "libsqlite3-sys"` `version = "0.35.0"`.
- Must contain `name = "tempusdeck"` `version = "0.1.0"`.
- If eframe/egui resolved to a different version → stop and report (means the requirement was misread).

### 4.4 Verify no build artifacts leaked into the repo
- `alpine-vm_vm_run_command` with `ls -a /multi-time-counter` → there must be NO `target` directory. (`generate-lockfile` does not build; a `target/` here means the command was wrong — stop and report.)

## 5. Sequencing decision (explicit)

- Task 1 compile validation is **deferred to Task 4** (first point where `docker-compose.yml` and `Dockerfile` exist; rust 1.82 toolchain is only guaranteed in the container).
- Task 1 runs exactly one cargo subcommand (`generate-lockfile`) because TODO Task 1 requires a tracked `Cargo.lock` and no lockfile can be produced on the host (no Rust on host). This is the only deviation from "commit code without running cargo" and is flagged to the caller for approval. If the caller rejects it, the alternative is: skip §4, commit Cargo.toml + src/main.rs only, and let Task 4 generate and commit `Cargo.lock` (this would violate TODO Task 1 wording — caller must decide).
- Known risk carried into Task 4: transitive MSRV/edition-2024 resolution on Cargo 1.82 (see §0). Task 4 owns the fix.

## 6. Step D — Pre-commit self-checks (host, no cargo)

1. `git -C C:\repo\multi-time-counter status --short` → expected exactly:
   - `?? Cargo.toml`
   - `?? Cargo.lock`
   - `?? src/` (contains `main.rs` only)
   - No other entries. Anything in `target/`, `logs/`, `dist/` → stop.
2. `git -C C:\repo\multi-time-counter check-ignore -v Cargo.lock Cargo.toml src/main.rs` → must print NOTHING and exit 1 (none ignored). If anything prints → stop and report (gitignore-compliance rule).
3. `read` `src/main.rs` and verify by eye: exactly one `use`, one struct, one impl with `new`, one `App` impl with `update`, one `main`, no comments, no `unwrap`, no `pub`, no `rusqlite`, no trailing whitespace, real newlines.
4. Spec acceptance §10 items 1–4 and 6 checked manually (item 5 is Task 4's).

## 7. Step E — Commit the code (Task 1 feature commit)

1. Stage explicit paths only:
   - `git -C C:\repo\multi-time-counter add Cargo.toml Cargo.lock src/main.rs`
2. `git -C C:\repo\multi-time-counter status --short` → three `A ` lines only.
3. Commit: `git -C C:\repo\multi-time-counter commit -m "feat: add Cargo skeleton and TempusDeck placeholder window"`
4. Do not push. Do not amend. Do not create tags.

## 8. Step F — Review (Task 4.3 gate; performed by reviewers, not the implementer)

Checklist for code-reviewer / code-simplifier:
- Cargo.toml matches §3.1 byte-for-byte in meaning (name, version, edition, 3 deps, `bundled` on rusqlite only).
- main.rs matches §3.2; no extra modules; struct private (no `pub`); method count = 2 impl methods + main.
- Repo rules: self-documenting (no comments), no commented-out code, methods ≤ 50 lines, file ≤ 200 lines, depth ≤ 2.
- Any fix → separate commit with rationale, same branch.

## 9. Step G — Documentation (Task 4.4; docs-specialist only)

Scope is limited to keep Task 1 honest:
- `.agent/project-structure.md`: move the Cargo/src entries from "# Planned (Wave 0)" to the real structure: `Cargo.toml`, `Cargo.lock`, `src/main.rs` (placeholder egui window). Keep the `# Folders in src/` header accurate: `src/` contains `main.rs` only.
- Do NOT touch `README.md`, `docs/build.md`, `CHANGELOG.md` in this task (Task 5 / v1.0.0 scope).
- Commit (docs-specialist): `docs: update project structure for Cargo skeleton`.

## 10. Step H — Front-end verification (Task 4.5a; frontend-specialist)

Verify against `.kilo/plans/20261209-wave0-foundation-build-harness-task1-frontend-spec.md` §10:
1. Cargo.toml contents as §3.1.
2. main.rs shapes as §3.2 (single import, `TempusDeckApp` unit struct, `new(_cc)`, `update(ctx, _frame)` with one CentralPanel + heading "TempusDeck" + label, `main` with viewport title/size).
3. No TODO/FIXME, no commented code, no dead code.
4. Cargo.lock present and tracked.
5. (Container build/lint validation is Task 4 — not here.)
6. `rusqlite` not referenced in `src/`.

## 11. Step I — Overall plan adherence (Task 4.5b; architector)

Compare the final diff (`git diff <main>..HEAD -- Cargo.toml Cargo.lock src/main.rs .agent/project-structure.md`) against §3, §4, §7, §9 of this plan. Expected commits on the branch from this task: (1) docs plan artifacts, (2) feat code, (3) docs structure, (4) TODO completion (§12). Nothing else.

## 12. Step J — Task completion (Task 4.6; implementer)

1. Edit `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`: append ` [DONE]` to the heading `### Task 1: Cargo project skeleton and initial version` only. Do not touch any other line (overwrite-todo-file-prevention rule).
2. Update `.agent/project-info/context.md` (Critical Closing Step): record Task 1 done, branch `feat/wave0-foundation-build-harness`, pinned versions (eframe/egui 0.31.1, rusqlite 0.37.0), and the open Task 4 risk (Cargo 1.82 MSRV resolution; compile not yet validated).
3. Stage explicit paths: `git -C C:\repo\multi-time-counter add .agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md .agent/project-info/context.md`
4. Check `git status --short` → only those two staged.
5. Commit: `git -C C:\repo\multi-time-counter commit -m "chore: mark Wave 0 Task 1 as done"`
6. Do not push.

## 13. Final commit sequence on branch (expected)

1. `docs: add Wave 0 Task 1 front-end spec and implementation plan`
2. `feat: add Cargo skeleton and TempusDeck placeholder window`
3. `docs: update project structure for Cargo skeleton`
4. `chore: mark Wave 0 Task 1 as done`

Any review fix commit (4.3) is inserted between 2 and 3 with its own message.

## 14. Out of scope (MUST NOT be done in Task 1)

- Dockerfile, docker-compose.yml, scripts/, .gitattributes, .gitignore edits, docs/build.md, README.md edits.
- Branch create/switch, merge, push, tags, version bumps, CHANGELOG entries.
- Any `cargo check/build/test/fmt/clippy` run (only `generate-lockfile` in §4.2).
- Any `rusqlite` code in `src/`; any module, domain type, DB code, timer logic.
- Editing any file not listed in §3, §4, §9, §12.

## 15. Risks

| Risk | Impact | Owner / mitigation |
|---|---|---|
| Cargo 1.82 resolves transitive crates with MSRV > 1.82 or edition 2024 | `cargo check --locked` fails in Task 4 | Task 4: `cargo update -p <crate> --precise <compatible>` inside container, re-lock, re-run |
| rusqlite declares no MSRV | Unverified compile | Task 4 compile is the gate; fallback pin `rusqlite = "0.32.1"` only if Task 4 fails and caller approves |
| Linux link needs system libs for eframe default features (wayland/x11 via dlopen) | Task 4 link error | Task 2 Dockerfile may need extra apt packages; Task 4 owns the fix |
| §4 cargo invocation deviates from "defer cargo" | Process deviation | Caller approval required before implementation |
</content>
