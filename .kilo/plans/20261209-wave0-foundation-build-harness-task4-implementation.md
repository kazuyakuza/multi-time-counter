# Implementation Plan — Wave 0 Task 4: Validate the harness end-to-end in the container

> Workflow step: 4.1b (analysis & implementation plan) for Task 4 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`.
> Global plan: `.kilo/plans/20261209-wave0-foundation-build-harness.md` (Task 4 pre-analysis).
> Target implementer: JUNIOR developer under 50% restriction. All decisions are fixed here.
> Branch: `feat/wave0-foundation-build-harness` (already checked out; do NOT create/switch branches).
> Date: 2026-12-09.

## 0. Scope

IN SCOPE:
- Build the image once on the VM.
- Run the dev-checks harness once on the VM.
- If (and only if) a failure class in §5 applies: apply the prescribed fix, commit it, re-run the harness.
- Record evidence (§6) and mark Task 1–4 completion only via the TODO task flow (§8 is limited to Task 4).

OUT OF SCOPE (do NOT do):
- Editing `Dockerfile`, `docker-compose.yml`, `scripts/dev-checks.sh`, `.gitattributes`, `.gitignore` for any reason other than what this plan states. Any Dockerfile change = STOP and report (§5 class e).
- Docs (`docs/build.md`, `README.md`, `.agent/project-structure.md`) — Task 5.
- `git push` of any kind. Push happens only in Step 5 of the Critical Workflow.
- Creating/switching branches, tags, merges, version bumps, CHANGELOG entries.
- Reading `Cargo.lock` on the host. The file is access-restricted by the environment ("blocked by ignore file"). Verify it through the VM (`ls`, `cat` is NOT allowed on it by the implementer — use only the harness outputs and `git` status).

## 1. Verified preconditions (checked by the architector at 4.1b; implementer re-checks in §2)

- Branch `feat/wave0-foundation-build-harness`; `git status --short` clean.
- Commits present: `cedc429 chore: mark Wave 0 Task 3 done`, `6fe37f1 feat: add dev-checks harness script and LF pin for shell scripts`, `c57ab2d feat: add container build harness ...`, plus Task 1 commits.
- `git ls-files --eol`: `Cargo.lock`, `Cargo.toml`, `src/main.rs`, `Dockerfile`, `docker-compose.yml`, `scripts/dev-checks.sh`, `.gitattributes` all `i/lf w/lf`. `scripts/dev-checks.sh` has `attr/text eol=lf`.
- VM share `/multi-time-counter` contains: `Cargo.toml`, `Cargo.lock`, `Dockerfile`, `docker-compose.yml`, `scripts/`, `src/`, `.gitattributes`, `.gitignore` (contains `target/` line already). No `target/` directory in the share root.
- `.gitignore` already covers `logs/`, `*.log`, `target/`, `dist/`. Log output is therefore never staged.
- `alpine-vm_vm_status`: `vmState: running | sshReachable: true` (verified at 4.1b).

## 2. Preconditions the implementer MUST re-check (STOP and report if any fails)

- P1 `git -C C:\repo\multi-time-counter branch --show-current` → `feat/wave0-foundation-build-harness`.
- P2 `git -C C:\repo\multi-time-counter status --short` → empty (this plan file is committed by the architector flow beforehand; if it appears as `??`, commit it first per §4.0).
- P3 `git -C C:\repo\multi-time-counter ls-files --eol -- scripts/dev-checks.sh Dockerfile docker-compose.yml` → all `i/lf w/lf`.
- P4 `alpine-vm_vm_status` → `vmState: running`, `sshReachable: true`. Otherwise STOP.
- P5 `alpine-vm_vm_run_command` with command `sh -c "ls /multi-time-counter/scripts /multi-time-counter/src && sh -n /multi-time-counter/scripts/dev-checks.sh && echo SYNTAX_OK"` → exit 0 and `SYNTAX_OK` in stdout. (`sh -n` = parse only.) If it fails → STOP and report (share mirror problem; do not work around).

## 3. Step-by-step MCP sequence (execute in this order, one command per call)

### 3.1 Build the image (once)

- Tool: `alpine-vm_vm_run_command`
- `command`: `docker compose -f /multi-time-counter/docker-compose.yml build rust`
- `timeoutMs`: `1800000` (30 min; first build pulls `rust:1.82-bookworm` and runs apt).
- Success: `exitCode` 0.
- Record: full `combinedOutput` into the evidence file (§6). Note the last lines (`Successfully tagged tempusdeck-rust:latest` or equivalent BuildKit `naming to docker.io/library/tempusdeck-rust:latest` line).
- Failure → §5 class a. Do NOT retry the build more than once without a reason visible in the output.

### 3.2 Run the harness

- Tool: `alpine-vm_vm_run_command`
- `command`: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
- `timeoutMs`: `1800000` (30 min; cold `cargo check`/`test`/`clippy` compile of eframe/egui + rusqlite bundled C build).
- Success criteria (ALL must hold):
  1. `exitCode` is `0` (authoritative).
  2. `combinedOutput` contains the four lines `PASS fmt-check exit=0 (<n> s)`, `PASS check exit=0 (<n> s)`, `PASS test exit=0 (<n> s)`, `PASS clippy exit=0 (<n> s)`.
  3. Final line of output is `ALL CHECKS PASSED`.
- MCP caveat: cargo stderr is written to the log file, not the console (script redirects `2>&1` into the log). Absence of cargo text in the console output is NOT a failure. The exit code and the `PASS`/`FAIL` lines are the evidence.
- If `exitCode` ≠ 0 or any `FAIL` line appears → go to §5 with the log (§3.3).

### 3.3 Read the full log (required after every run, pass or fail)

1. `alpine-vm_vm_run_command` with command `sh -c "ls -la /multi-time-counter/logs/checks"` → identify the newest `dev-checks-<UTC>.log` (the name is also printed on the first console line `dev-checks starting; log file: logs/checks/dev-checks-<UTC>.log`).
2. `alpine-vm_vm_run_command` with command `sh -c "cat /multi-time-counter/logs/checks/dev-checks-<UTC>.log"` (replace `<UTC>` with the exact name). `timeoutMs`: `120000`.
3. Record the file path, the `PASS`/`FAIL` lines, and the `ALL CHECKS PASSED` or `N CHECK(S) FAILED` line.
4. For a FAIL: the cargo error lines in this log identify the §5 class. Quote the first `error` line verbatim in the evidence.

### 3.4 Post-run repo-shape verification (mandatory, after the final passing run)

1. `alpine-vm_vm_run_command` with command `sh -c "ls -a /multi-time-counter"` → there must be NO `target` entry. (`CARGO_TARGET_DIR=/cargo-target`; a `target` entry means the env was lost → STOP and report.)
2. `alpine-vm_vm_run_command` with command `sh -c "docker volume inspect tempusdeck-target --format {{.Name}}"` → prints `tempusdeck-target` (named volume exists; artifacts live there).
3. `git -C C:\repo\multi-time-counter status --short` on the host → empty, or contains ONLY ignored-artifact-free entries. Expected: EMPTY (logs/ is gitignored). Any entry = STOP and report; do not commit it.
4. `git -C C:\repo\multi-time-counter diff --stat -- Cargo.lock` → empty (the `--locked` flag must have left the lockfile untouched). Note: `git diff` is a git command, allowed on host; it does not read Cargo.lock content into the agent context.

## 4. Commit rules (apply only when a fix was needed in §5)

### 4.0 Architector plan file commit (before any run)

- If `git status --short` shows `?? .kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md`:
  - `git -C C:\repo\multi-time-counter add .kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md`
  - `git -C C:\repo\multi-time-counter commit -m "docs: add Wave 0 Task 4 implementation plan"`

### 4.1 General rules for every fix commit

- Stage by explicit path only. Never `git add .`, `git add -A`, or `git add -f`.
- Before every commit: `git status --short` and confirm only the intended paths. Anything under `logs/`, `target/`, or matching `.gitignore` → `git restore --staged <path>`; never force-add.
- Commit message is prescribed per class (§5). Do NOT amend. Do NOT use `--no-verify`. Do NOT push.
- One fix = one commit. Each fix commit is followed by a harness re-run (§3.2).

## 5. Failure playbook (decisions encoded; do not improvise)

Read the FIRST failing `FAIL <name>` line and its log section, then take exactly the class below.

### 5a. Image build failure (`docker compose ... build rust` exit ≠ 0)

- Cause types: apt mirror/network error, rustup component/target download failure, Docker Hub pull failure.
- Action: capture `combinedOutput` and the failing step. STOP. Report to caller. Do NOT change `Dockerfile`. Do NOT retry more than once (retry only for an obvious transient network error, identical command).

### 5b. `fmt-check` FAIL (`cargo fmt --check` exit ≠ 0)

- Cause: formatting drift in `src/main.rs` or `Cargo.toml`-independent Rust source.
- Action (one-off normalize in a container, root, bind mount):
  - `alpine-vm_vm_run_command` command: `docker run --rm -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.82-bookworm cargo fmt`
  - `timeoutMs`: `600000`.
  - Then `alpine-vm_vm_run_command` command: `sh -c "docker run --rm -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.82-bookworm cargo fmt --check"` → must exit 0 (this confirms normalization; `timeoutMs` 600000).
  - Host: `git -C C:\repo\multi-time-counter diff --stat` → shows only `src/main.rs` (and/or `Cargo.toml` if rustfmt changed it; if `Cargo.lock` appears → STOP and report).
  - Stage: `git -C C:\repo\multi-time-counter add src/main.rs` (use the exact paths shown by `diff --stat`).
  - Commit: `git -C C:\repo\multi-time-counter commit -m "style: run cargo fmt"`.
  - Re-run §3.2.
- Note: `cargo fmt` runs without `--locked` on purpose; it never touches the lockfile.

### 5c. `check` / `test` / `clippy` FAIL caused by MSRV or edition 2024 (Cargo 1.82 resolves newer transitive crates)

- Signatures in the log (any one): `requires rustc 1.8` / `is not supported by the following packages` / `rustc 1.8x or newer` / `edition2024` / `feature \`edition2024\` is required` / `unsupported` manifest edition.
- Mandatory procedure:
  1. Identify the offending crate name and current version from the log line (the `error: ... <crate> v<ver>` text).
  2. Determine a compatible version from the crates.io registry (fact source = crates.io API, not guessing):
     - `webfetch` URL: `https://crates.io/api/v1/crates/<crate>/versions` (JSON; fields `num`, `rust_version`, `yanked`, `edition`).
     - Selection rule: highest `num` where `yanked` is false, `rust_version` is `null` or ≤ `1.82`, and the version is a semver-compatible release that satisfies the requirement in `Cargo.toml` (or the parent dependency's requirement). If no candidate exists → STOP and report.
  3. Pin in one-off container (root, bind mount, no `--locked`):
     - `alpine-vm_vm_run_command` command: `docker run --rm -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.82-bookworm cargo update -p <crate> --precise <chosen-version>` (`timeoutMs` 600000).
     - Exit code must be 0. If cargo reports a conflict → STOP and report (do not add a second pin on your own).
  4. Host check: `git -C C:\repo\multi-time-counter diff --stat -- Cargo.lock` → only `Cargo.lock` changed; `Cargo.toml` unchanged.
  5. Stage: `git -C C:\repo\multi-time-counter add Cargo.lock`.
  6. Commit: `git -C C:\repo\multi-time-counter commit -m "fix: pin <crate> <chosen-version> for Rust 1.82 MSRV"`.
  7. Re-run §3.2.
- Cycle limit: at most 3 fix cycles (each = one commit + one harness run) in total for Task 4. If a 4th cycle would be needed → STOP and report with the full list of pins.
- `rusqlite` 0.37.0 has no declared `rust-version` (verified 4.1b). If the offending crate is `rusqlite`/`libsqlite3-sys` and the error is a compile error inside the `cc`/C build (not a manifest/MSRV error) → class 5f (STOP).

### 5d. `clippy` FAIL with warnings in `src/main.rs` (only `-D warnings` failures, no compile error)

- Allowed fix ONLY for trivial code issues in `src/main.rs`: renaming a binding, removing a redundant `return`, replacing a clippy-suggested idiom with the suggested one, removing an unused `use`. Nothing else.
- Structural issues (new module, new type, changed behavior, changed `main`/`update` shape, `#[allow(...)]` attributes) → STOP and report.
- Procedure: fix in `src/main.rs` via `edit`; re-run the same one-off format check (§5b, `cargo fmt --check` in container) to keep format clean; stage `src/main.rs`; commit `fix: resolve clippy warning in main.rs`; re-run §3.2.

### 5e. `x86_64-w64-mingw32-objdump` (or `x86_64-w64-mingw32-gcc`) not found

- The dev-checks harness does NOT call objdump or the MinGW gcc, so this does not cause a `FAIL` line. It is detected by the optional tool-presence check in §7 (informational).
- If the tool is missing: STOP and report to caller. The Dockerfile change (adding a package) is a plan-level decision. Do NOT edit `Dockerfile` and do NOT add any package on your own.

### 5f. Link error or C-toolchain error (e.g. `cannot find -lxkbcommon`, `-lX11`, `-lwayland`, `cc` failing in `libsqlite3-sys`)

- Action: capture the first linker/cc error line verbatim. STOP and report. (Root cause would be a missing system library in the Dockerfile = plan-level decision.)

### 5g. Any other failure (unknown class, timeout, `timedOut` true, exit code not 0 without a known signature)

- STOP and report with: `exitCode`, `timedOut`, the log file path, the first `error` line. No speculative fixes.

## 6. Evidence and logging (mandatory)

- Per run, record in the final report (not in a new file):
  - Run label (`build`, `run-1`, `run-2`, …), command string, `timeoutMs`, `exitCode`, `timedOut`.
  - The four `PASS` lines (or the `FAIL` line), and the final summary line.
  - The log file path on the VM: `/multi-time-counter/logs/checks/dev-checks-<UTC>.log` and its host equivalent `C:\repo\multi-time-counter\logs\checks\dev-checks-<UTC>.log` (gitignored).
- Build output: record `exitCode` and the final "naming to ..." line.
- Do NOT create new markdown evidence files (markdown-generation rule). Evidence goes into the step report to the caller.

## 7. Optional informational tool-presence check (does not gate Task 4)

Run only after a PASSing harness run:
- `alpine-vm_vm_run_command` command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust x86_64-w64-mingw32-objdump --version` (`timeoutMs` 600000). Record exit code.
- `alpine-vm_vm_run_command` command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust rustup target list --installed` → must list `x86_64-pc-windows-gnu`. Record.
- If objdump is missing → class 5e (report, do not fix).
- The TODO does not require these; they are recorded as Task 2 handoff evidence only.

## 8. Task completion (Task 4.6 — implementer, only after a PASSing run and §3.4 green)

1. Edit `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`: append ` [DONE]` to the heading `### Task 4: Validate the harness end-to-end in the container` only. Do not touch any other line (overwrite-todo-file-prevention rule). Use `edit` with oldString of the exact heading line.
2. Stage: `git -C C:\repo\multi-time-counter add .agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`
3. `git -C C:\repo\multi-time-counter status --short` → only that TODO file staged.
4. Commit: `git -C C:\repo\multi-time-counter commit -m "chore: mark Wave 0 Task 4 as done"`.
5. Do NOT push.

Note: `.agent/project-info/context.md` is updated in the Task 5/Step 5 flow, not here (Task 4 records its evidence in the step report only).

## 9. Code review (4.3 — caller-executed) and documentation (4.4)

- 4.3: code-reviewer checks the fix commits (if any) against the playbook: one class per commit, explicit staging, no `Dockerfile`/`docker-compose.yml`/`scripts/` changes, no `Cargo.toml` changes.
- 4.4: no documentation edits in Task 4. `docs/build.md` and README are Task 5. Do not edit them now.

## 10. Final report contract (implementer → caller)

Report exactly:
- Done: list of run labels with `exitCode` and the final summary line; list of commits made (hash + message), or "no fix commits"; log file path(s).
- Not done: 4.3, 4.4, push, Task 5, any STOP class hit.
- If a STOP class (§5) was hit: state class letter, command, `exitCode`, first error line verbatim.

## 11. Plan-vs-TODO compliance (architector self-review)

| TODO Task 4 requirement | Covered by |
|---|---|
| `docker compose -f /multi-time-counter/docker-compose.yml build rust` | §3.1 (verbatim) |
| `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` | §3.2 (verbatim) |
| Must end `ALL CHECKS PASSED` with exit 0 | §3.2 success criteria 1–3 |
| Exit code authoritative; missing cargo stderr is not failure | §3.2 caveat; §6 |
| Log evidence | §3.3, §6 |
| No `target/` in repo root | §3.4 step 1 |
| Fixes committed with rationale | §4, §5 (b, c, d) |
| MSRV risk from Task 1 handled here | §5c |
| Timeouts for build and harness | §3.1 (1,800,000 ms), §3.2 (1,800,000 ms); fix containers 600,000 ms |

## 12. Known limitations recorded (not decided here, caller informed)

1. `Cargo.lock` was generated in Task 1 with Cargo 1.82 (no MSRV-aware resolver before Cargo 1.84). If the harness passes on first run, no pin is needed; if not, §5c applies.
2. The harness does not exercise objdump or the MinGW gcc; the Windows cross-build is a Wave 6 concern. §7 is informational only.
3. `Cargo.lock` is access-restricted for the architector's host read tool; verification is by harness result and `git diff --stat`, not by reading file content.
4. Root-owned artifacts (`logs/`) are created on the VM share by the container; they are gitignored and never staged.

## 13. AMENDMENT (Planner, 2026-12-09, user-approved): Option B recovery path — MSRV-aware lockfile

The §5c cycle limit was reached (pins: calloop 0.14.4, calloop-wayland-source 0.4.1,
idna_adapter 1.2.1; next failure: getrandom 0.4.4 requires edition 2024). The user
approved, in order: (B) MSRV-aware lockfile regeneration while KEEPING the 1.82
toolchain pin; only if that still fails → fall back to a modern Rust base image
(rust:1.99.1-bookworm) and update references across the project (approved deviation).

### 13.1 Exact recovery steps (execute in this order)

1. Host edit `Cargo.toml`: add the line `rust-version = "1.82"` directly after the
   `edition = "2021"` line. Nothing else changes.
2. Delete `Cargo.lock` from the repo (host `git rm Cargo.lock` — staged deletion; do
   not use `rm` alone). A fresh resolution is required; the existing lockfile's
   hand-pins must not be preserved.
3. Regenerate the lockfile with an MSRV-aware cargo (≥ 1.84) in a one-off container
   on the VM (root, bind mount; the resolver reads `rust-version = "1.82"` from
   Cargo.toml and selects transitive versions compatible with it):
   - `alpine-vm_vm_run_command` command:
     `sh -c "docker run --rm -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.84-bookworm cargo generate-lockfile"`
   - `timeoutMs`: `600000`. Success: `exitCode` 0. If the image tag
     `rust:1.84-bookworm` does not resolve, use `rust:1-bookworm` instead.
   - Note: the lockfile format written by cargo ≥ 1.84 is readable by cargo 1.82
     (lockfile v4 has been readable since 1.78). If the harness's cargo 1.82 rejects
     the lockfile format, STOP and report (that becomes the modern-Rust fallback).
4. Host commit (stage by name; gitignore compliance): `Cargo.toml` + `Cargo.lock`
   → commit message: `fix: declare rust-version 1.82 and regenerate lockfile with MSRV-aware resolver`.
5. Re-run §3.2 (harness, cargo 1.82 inside the pinned image, `--locked`).
6. If the harness now passes → continue with §3.4, §7, §8 as normal.
7. If the harness STILL fails with MSRV/edition errors (more hand-pins needed) →
   STOP. Do NOT hand-pin further. Report; the modern-Rust fallback (§13.2) is then
   executed by the Planner flow, not by the implementer.

### 13.2 ACTIVE FALLBACK (modern Rust base) — user-approved 2026-12-09, execute now

Option B failed in practice: even with `rust-version = "1.82"` declared, the cargo
1.84 resolver still locked edition-2024 crates (`idna_adapter 1.2.2`, `calloop 0.14.5`,
`getrandom 0.4.4`) and cargo 1.82 cannot parse them. Per the user decision, switch the
container toolchain to a modern Rust and update project references.

#### 13.2.1 Exact steps (implementer executes, in order)

1. Host edit `Dockerfile`: change the FROM line to `FROM rust:1.99.1-bookworm`
   (img-scroller parity) and update the base-image rationale comment accordingly
   (modern Rust base; img-scroller-style pin; no MSRV constraint on the resolver).
   Nothing else in the Dockerfile changes.
2. Host edit `Cargo.toml`: REMOVE the `rust-version = "1.82"` line (it was an aid for
   the abandoned 1.82-resolver strategy; with a modern base it would needlessly
   constrain future dependency resolution). Edition stays `2021`; `eframe 0.31.1`,
   `egui 0.31.1`, `rusqlite 0.37.0 (bundled)` stay unchanged.
3. Regenerate the lockfile fresh in the new base (one-off container, root, bind mount):
   - `alpine-vm_vm_run_command` command:
     `sh -c "docker run --rm -e CARGO_HOME=/tmp/cargo -v /multi-time-counter:/multi-time-counter -w /multi-time-counter rust:1.99.1-bookworm cargo generate-lockfile"`
   - `timeoutMs`: `600000`. Success: `exitCode` 0. (This wipes the three §5c hand-pins
     and any 1.84-era pins by fresh resolution.)
4. Host commits (stage by name, gitignore compliance), in this order:
   - `Cargo.toml` + `Cargo.lock` → `fix: drop 1.82 MSRV constraint and regenerate lockfile for modern Rust base`
   - `Dockerfile` → `fix: base container image on rust 1.99.1 for modern toolchain`
   - The planner's amended plan file `.kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md` → `docs: amend Task 4 plan with MSRV recovery and modern-Rust fallback`
5. Rebuild the image (§3.1 verbatim; the FROM change requires a full rebuild).
6. Re-run the harness (§3.2 verbatim). Expected: `ALL CHECKS PASSED`, exit 0.
7. On pass → §3.4 repo-shape verification, then §7 informational checks, then §8
   Task completion.
8. On failure → classify with §5 (build errors → 5a; fmt → 5b; clippy → 5d; link/C → 5f;
   unknown → 5g). MSRV/edition errors are NOT expected under rust 1.99.1; if one
   appears anyway → STOP and report (5g).

#### 13.2.2 Reference-update handoff (NOT implementer work in Task 4)

The toolchain references across the project (`.agent/project-info/tech.md` "Rust 1.82"
pin, `architecture.md` note, README, `docs/build.md` in Task 5, `.agent/project-info/context.md`)
must be updated to the modern base (`rust:1.99.1-bookworm`) — this is Planner/docs
scope in the Task 5 documentation cycle and the Critical Workflow closing steps. The
TODO file is historical record and is NOT rewritten (only `[DONE]` marks are added).

### 13.3 Amendment bookkeeping

- Commits made under §5c before this amendment (calloop, calloop-wayland-source,
  idna_adapter pins) stay in history; §13.1 step 2 removes their pins from the tree.
- The 3-cycle cap of §5c no longer applies; it is replaced by the single §13.1
  recovery cycle plus the §13.2 fallback decision.
- Evidence rules of §6 apply unchanged to the recovery runs.
