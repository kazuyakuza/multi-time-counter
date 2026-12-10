# Task 1 Implementation Plan — No Console Window on Windows (Wave 2 Follow-up)

> 4.1b plan for **Task 1** of `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md`
> ("No console window on Windows — running tempusdeck.exe opens a console/cmd
> window alongside the GUI. Prevent it…").
> Front-end related (launch behavior). Implemented against the updated 4.1a spec
> `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` → revision section
> **R1** (console-free release launch) and checklist item **V20** (§R7).
> Global plan: `.kilo/plans/20261210-wave2-ui-polish.md` — decision **D-A is FIXED**
> (exact attribute + policy quoted below). This plan encodes D-A for a JUNIOR
> implementer under 50% restriction: do not re-decide anything. If a step is
> ambiguous or blocked, STOP and return a question to the caller.

## 0. Scope & Out-of-Scope

**In scope (this task only):** one attribute line added to `src/main.rs`,
container gate, Windows cross-build proofs (debug + release + subsystem
inspection), one commit on `feat/wave2-ui-polish`.

**Explicitly OUT of scope — do NOT touch:**
- Tasks 2–5 of the TODO file (readability/hierarchy, stable order, history
  dates, window fit) and Task 6 (spec/docs updates).
- `src/lib.rs`, `src/app/**`, `Cargo.toml`, `Cargo.lock` (no dependency or
  version change; D-G: version stays `0.1.0`), `Dockerfile`, `docker-compose.yml`,
  `scripts/`, `docs/`, `.gitignore`, any `.agent/` or `.kilo/` file.
- `dist/` copy of the exe (that is the planner's step 6; this task only builds).
- TODO-file `[DONE]` marks (workflow step 4.6), git push (workflow step 5),
  branch creation/switch (workflow step 2 — branch must already exist).
- Q1 (paused-only stale frame) and all Wave 2 open items — no repaint or
  update()-arrangement change is permitted by this task.

## 1. Pre-Verified Technical Facts (basis for the edit; do not re-research)

1. **Attribute semantics (verified against the Rust Reference, current edition 2021):**
   `#![windows_subsystem = "windows"]` is a MetaNameValueStr inner attribute,
   applicable **only at the crate root of a `bin` crate**; it is *ignored on
   non-Windows targets and non-bin crate types*. `"console"` is the default
   subsystem (a new console window is created alongside the GUI — the observed
   bug). `"windows"` runs detached from any console. Because `windows_subsystem`
   cannot take a plain `cfg`, it is combined with `cfg_attr`. The predicate
   `not(debug_assertions)` is false in debug/test builds (cargo default:
   `debug_assertions` on for `cargo build`/`test` without `--release`) and true
   in release builds → release gets `"windows"`, debug keeps `"console"`.
2. **Crate shape:** the package is lib+bin — `src/lib.rs` (library `tempusdeck`)
   plus `src/main.rs` (the bin target). Therefore the attribute goes in
   `src/main.rs` ONLY. It must never be added to `src/lib.rs` (lib crate type ⇒
   ignored/misapplied per R1: "no other subsystem attribute … is added").
3. **Placement:** inner attributes (`#![…]`) must precede the first item. Inner
   doc comments (`//!`) are themselves inner attributes, so `#![cfg_attr(…)]` on
   line 1, followed by the existing `//!` doc comment, is legal and is the
   pinned form (matches D-A "at the top of `src/main.rs`").
4. **Toolchain compatibility:** eframe/egui 0.31.1 do not set their own
   `windows_subsystem`; nothing in the codebase sets it today (verified:
   `grep windows_subsystem src/` has zero hits at HEAD). The MinGW cross
   toolchain (`x86_64-w64-mingw32-gcc` linker) honors the subsystem flag from
   the Rust target spec — the release cross-build must still link.
5. **Current `src/main.rs` (23 lines) at planning-time HEAD** — the only file
   this task edits:
   ```rust
   //! Binary entry point: configures the eframe window and boots `TempusDeckApp`
   //! from the `app` module.

   use eframe::egui;

   use tempusdeck::app::TempusDeckApp;

   const APP_NAME: &str = "TempusDeck";

   fn main() -> eframe::Result {
       let native_options = eframe::NativeOptions {
           viewport: egui::ViewportBuilder::default()
               .with_title(APP_NAME)
               .with_resizable(true)
               .with_inner_size([600.0, 400.0]),
           ..eframe::NativeOptions::default()
       };
       eframe::run_native(
           APP_NAME,
           native_options,
           Box::new(|creation_context| Ok(Box::new(TempusDeckApp::new(creation_context)?))),
       )
   }
   ```
   (Body beyond line 2 is shown for reference only — the edit touches nothing
   below line 2. Note: Task 5 later restructures this file; do NOT pre-apply
   anything from D-F.)

**FIXED POLICY (D-A + spec R1, quoted for the implementer):** GUI-only
(`windows_subsystem = "windows"`) in release builds; debug builds keep the
console for `cargo run` diagnostics; tests are not migrated to a separate entry
point; no logging/console-management API is introduced.

## 2. Environment & Execution Constraints (fixed)

- Host has **no Rust/Cargo**. All cargo commands run inside the Docker container
  on the Alpine VM via the `alpine-vm` MCP:
  1. ALWAYS call `alpine-vm_vm_status` first; if the VM is down/SSH-unreachable,
     STOP and report to the caller.
  2. The command argument must start with an allowed prefix (`docker`, `sh`).
     To run more than one shell step, wrap in a single `sh -c "<command>"`.
  3. **Exit code is authoritative**; cargo stderr may be missing from captured
     VM output — that is not a failure signal. Check logs are written to
     `logs/checks/` (gitignored, `.gitignore` line 18).
- Gate (required green, exit 0, before any commit):
  ```
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
  ```
  Acceptance: `ALL CHECKS PASSED` and exit code 0 (fmt-check, check, test,
  clippy).
- Cross-builds use the env-var linker pattern (no `.cargo/config.toml` exists):
  `-e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc`.
  Artifacts land in the named volume (`CARGO_TARGET_DIR=/cargo-target`),
  NOT in the repo tree — never add `target/` to the repo.
- Code rules: files ≤ 200 lines, no commented-out code, self-documenting names,
  no `#[allow(...)]`. This task adds one line; `src/main.rs` stays ~24 lines.
- No global installs, no tmp folders outside the working directory.

## 3. Preconditions (verify before editing; STOP on failure)

1. **Branch check:** host shell, single command (no chains):
   ```
   git branch --show-current
   ```
   Must print `feat/wave2-ui-polish`. If not, STOP and return the question to
   the caller (branch creation is workflow step 2, not this task).
2. **Clean-state check:**
   ```
   git status
   ```
   Expected at planning time (record actual output in the summary):
   - `modified: .kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
     (4.1a revision, R0–R7 — owned by the spec step; leave it UNSTAGED, do not
     commit it in this task, and do not revert it);
   - untracked `.playwright-mcp/` (tooling artifact; NOT gitignored — leave it
     untouched, never stage it, and report it to the caller in the summary so
     the planner can decide cleanup).
   If `src/main.rs` already contains `windows_subsystem` or shows unexpected
   modifications, STOP and report.
3. **Gitignore compliance (rule):** read `.gitignore` before committing. Staging
   list for this task is exactly `src/main.rs`; `logs/`, `dist/`, `target/`,
   `.playwright-mcp/` and the spec file must remain unstaged.

## 4. Step 1 — Edit `src/main.rs` (the only source change)

Use the `edit` tool (no shell file manipulation). Two edits, exactly:

**Edit 1 — insert the attribute as the new line 1.**
- oldString: `//! Binary entry point: configures the eframe window and boots `TempusDeckApp``
- newString:
  ```rust
  #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

  //! Binary entry point: configures the eframe window and boots `TempusDeckApp`
  ```
(with real newlines, not `\n` literals — newline-prevention rule).

**Pinned final `src/main.rs` content (24 lines) — the file must match this
exactly after the edit; do not reorder, reword, or reflow anything else:**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: configures the eframe window and boots `TempusDeckApp`
//! from the `app` module.

use eframe::egui;

use tempusdeck::app::TempusDeckApp;

const APP_NAME: &str = "TempusDeck";

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|creation_context| Ok(Box::new(TempusDeckApp::new(creation_context)?))),
    )
}
```

**Hard requirements encoded here (reviewer will diff against these):**
- Attribute is INNER (`#![…]`), MetaNameValueStr value `"windows"`, wrapped in
  `cfg_attr(not(debug_assertions), …)` — one single line, exactly as pinned.
- It sits at the very top of `src/main.rs`, before the first item, and appears
  in the crate exactly once (Reference: only the first use has effect; rustc
  lints against later uses).
- No second attribute anywhere; nothing added to `src/lib.rs`; no other line of
  `main.rs` changed.

## 5. Step 2 — Container Gate (via `alpine-vm` MCP)

1. `alpine-vm_vm_status` → must be running + SSH reachable, else STOP.
2. Run the gate (§2 exact command). Record: exit code, the printed log file path
   (`logs/checks/dev-checks-<UTC>.log`), and the `PASS|FAIL` line per check.
3. Acceptance: exit 0 **and** `ALL CHECKS PASSED`. On any FAIL: STOP, report
   log filename + failing check to the caller; do NOT fix unrelated failures
   (e.g. a pre-existing flaky check) and do NOT touch `--locked`.

## 6. Step 3 — Windows Cross-Build Proofs (via `alpine-vm` MCP)

All three commands are single `docker`-prefixed invocations. Exit code 0 is
required for each; on failure STOP and report (never remove `--locked`, never
change dependencies).

1. **Debug cross-build (policy side A — console kept):**
   ```
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo build --locked --target x86_64-pc-windows-gnu
   ```
   (Same command as Wave 2 Tasks 3–4 — proves debug still links unchanged.)
2. **Release cross-build (policy side B — GUI subsystem):**
   ```
   docker compose -f /multi-time-counter/docker-compose.yml run --rm -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc rust cargo build --locked --release --target x86_64-pc-windows-gnu
   ```
3. **Subsystem proof — release exe must report GUI.** Single command:
   ```
   sh -c "x86_64-w64-mingw32-objdump -p /cargo-target/x86_64-pc-windows-gnu/release/tempusdeck.exe | grep -i subsystem"
   ```
   Expected output line contains: `Subsystem 00000002 (Windows GUI)`.
4. **Subsystem proof — debug exe must still report CUI (console):**
   ```
   sh -c "x86_64-w64-mingw32-objdump -p /cargo-target/x86_64-pc-windows-gnu/debug/tempusdeck.exe | grep -i subsystem"
   ```
   Expected output line contains: `Subsystem 00000003 (Windows CUI)`.
5. Record both objdump outputs verbatim in the completion summary. These are the
   static proofs for spec **V20**; the operator-visible proof (double-clicking
   the rebuilt release exe shows GUI only, no cmd window) is captured later by
   the planner when the exe is copied to `dist/` (step 6 of the global plan) —
   do NOT copy anything to `dist/` in this task.

## 7. Step 4 — Commit (git actions for this task only)

1. Re-run `git status` and re-read `.gitignore` (rule).
2. Stage exactly one file (single command):
   ```
   git add src/main.rs
   ```
3. Verify the staged set before committing (single command, no chains):
   ```
   git diff --cached --stat
   ```
   Must show exactly `src/main.rs` (+1/−0 or +1/−1 at most). If anything else is
   staged (e.g. the spec file, `.playwright-mcp/`, logs): unstage it with
   `git reset HEAD <path>` and re-verify; never force-add gitignored files.
4. Commit (single command):
   ```
   git commit -m "fix(app): open gui-only window in release builds"
   ```
5. Do NOT push (restricted to workflow step 5), do NOT create commits on any
   other branch, do NOT merge.

## 8. Verification Checklist (implementer self-check before the summary)

| # | Check | Expected |
|---|---|---|
| 1 | `git branch --show-current` | `feat/wave2-ui-polish` |
| 2 | Gate output | `ALL CHECKS PASSED`, exit 0, log filename recorded |
| 3 | Debug cross-build exit code | 0 |
| 4 | Release cross-build exit code | 0 |
| 5 | Release objdump | `Subsystem 00000002 (Windows GUI)` |
| 6 | Debug objdump | `Subsystem 00000003 (Windows CUI)` |
| 7 | `git diff --cached --stat` before commit | only `src/main.rs` |
| 8 | `src/main.rs` line count | 24 (≤ 200 max-lines rule) |
| 9 | `grep -c windows_subsystem src/main.rs` (VM or host) | exactly 1 |
| 10 | `grep -rn windows_subsystem src/` | single hit, in `src/main.rs:1` only |

Also confirm in the summary: what was done, what was NOT done, gate log
filename, both objdump outputs, commit hash, and the two flagged working-tree
items (unstaged 4.1a spec file; untracked `.playwright-mcp/`).

## 9. Post-Implementation Workflow Notes (for the planner, not the implementer)

- **4.3 review/simplifier:** reviewers diff `src/main.rs` against §4's pinned
  content; a simplification pass is not expected for a one-line attribute —
  reviewers should return "not required" unless the attribute deviates from the
  pinned form.
- **4.4 docs:** no doc changes belong to Task 1. The launch-behavior policy is
  already documented in spec R1; `docs/egui-ui-conventions.md`,
  `.agent/project-structure.md` and `.agent/project-info/architecture.md`
  updates are consolidated in Task 6 (D-I). Code needs no comments
  (self-documenting-code rule — the attribute is standard Rust).
- **4.5a:** frontend-specialist verifies Task 1 against spec **R1** and
  checklist **V20** (static: exact attribute, release-GUI/debug-CUI policy,
  no other subsystem change; operator-side GUI smoke is deferred to the
  planner's dist/ handoff).
- **4.6:** planner/implementer appends `[DONE]` to the Task 1 heading in the
  TODO file only after 4.5 passes.
