# Implementation Plan — Wave 0 Task 3: Dev-checks harness script

> Source TODO: `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md` → section `### Task 3: Dev-checks harness script`
> Global plan: `.kilo/plans/20261209-wave0-foundation-build-harness.md` (Task 3 pre-analysis, Step 4.1b)
> Target implementer: JUNIOR developer under 50% restriction (no scope, architecture, or unrelated-file decisions).
> Scope: create `scripts/dev-checks.sh` and `.gitattributes`; commit them. NO container runs, NO push, NO Task 4/5 work.

## 0. Verified repo facts (basis for this plan)

- Branch: `feat/wave0-foundation-build-harness` (verified via `git branch --show-current`).
- Last commits: `fb9d447 chore: mark Wave 0 Task 2 done`, `c57ab2d feat: add container build harness ...`, `7c30607 docs: add Wave 0 Task 2 implementation plan`. Commit style: `docs:` plan commit, then `feat:` implementation commit, then `chore: mark ... done`.
- `git status --short`: clean.
- `scripts/` does NOT exist. `.gitattributes` does NOT exist. Both are created by this task.
- `.gitignore` covers `logs/` (line 18) and `*.log` (line 17), `target/`, `dist/`, `.git-credentials` (line 35). `logs/checks/` output is therefore never staged.
- `.git/config` contains no `core.autocrlf`. Working-tree files show `w/crlf` for many tracked files (e.g. `AGENTS.md`, `.kilo/rules/*`) while `git status` is clean → host git normalizes via a global `core.autocrlf=true` (caller-stated). Consequence: without an attribute, checkout writes CRLF. The `.gitattributes` rule `*.sh text eol=lf` overrides this for `*.sh` only.
- Reference script read: `C:\repo\img-scroller\scripts\dev-checks.sh`. Its `.gitattributes` contains `*.sh text eol=lf` as its first line (plus packaging-specific lines that do NOT apply here).
- Existing `tech.md` (lines 25–30) already states the planned harness contract; no changes to `tech.md` in this task.

## 1. High-level approach

1. Pre-checks (branch, clean tree, target paths absent).
2. Commit this plan file first (project pattern: `docs:` plan commit precedes `feat:` commit).
3. Create `.gitattributes` with exactly one rule.
4. Create `scripts/dev-checks.sh` as the reference-derived POSIX sh script defined in §4 (FORCE_FAIL removed, cargo output routed to the log file, repo-root resolution added).
5. Stage the two files by name, verify LF endings in index and worktree via `git ls-files --eol`, verify `sh` parses the script (parse-only, on the VM, no container).
6. Commit `feat:` with exactly those two files.
7. Report. Step 4.6 (`[DONE]` marking) is NOT part of this step.

## 2. Pre-checks (STOP conditions)

Run each as a single command.

- P1: `git -C C:\repo\multi-time-counter branch --show-current`
  - Expected: `feat/wave0-foundation-build-harness`. Otherwise STOP and return to caller.
- P2: `git -C C:\repo\multi-time-counter status --short`
  - Expected: empty output, or only `?? .kilo/plans/20261209-wave0-foundation-build-harness-task3-implementation.md` (this plan file). Any other entry → STOP and return to caller.
- P3: `ls C:\repo\multi-time-counter\scripts`
  - Expected: "cannot find"/not found. If the folder exists → STOP and return to caller.
- P4: `ls C:\repo\multi-time-counter\.gitattributes`
  - Expected: not found. If it exists → STOP and return to caller (do not overwrite an unknown file).

## 3. Git step A — commit this plan file (plan artifact)

- A1: `git -C C:\repo\multi-time-counter add .kilo/plans/20261209-wave0-foundation-build-harness-task3-implementation.md`
- A2: `git -C C:\repo\multi-time-counter commit -m "docs: add Wave 0 Task 3 implementation plan"`
- A3: `git -C C:\repo\multi-time-counter status --short` → expected empty.

## 4. Code step B — create `.gitattributes`

### 4.1 Decision (encoded, do not change)

- Content is EXACTLY one rule line: `*.sh text eol=lf`
- Do NOT add other rules (no `* text=auto`, no packaging rules from img-scroller, no `*.cmd eol=crlf`).
  Rationale: the TODO specifies only the `*.sh` rule; a broad `* text=auto` would change how every existing CRLF worktree file is normalized and is out of Task 3 scope.

### 4.2 Action

- Use the `write` tool with:
  - `filePath`: `C:\repo\multi-time-counter\.gitattributes`
  - `content`: `*.sh text eol=lf` followed by ONE real LF newline at the end. No CR characters. No extra blank lines.

## 5. Code step C — create `scripts/dev-checks.sh`

### 5.1 Pre-action

- Re-read `.agent/project-structure.md` (rule: check before creating folders/files). It already lists `scripts/dev-checks.sh` under "Planned (Wave 0)"; no edit to that file in this task.
- Create the folder: `mkdir C:\repo\multi-time-counter\scripts` (bash tool; single command).

### 5.2 Encoded contract (every item is mandatory)

1. POSIX `sh` only. Shebang `#!/bin/sh`. No `[[ ]]`, no `local`, no `function` keyword, no `pipefail`, no arrays, no `$'...'`, no `source`.
2. `set -u` as the first executable line.
3. Working-directory independence: script changes to the repository root (parent of `scripts/`) before anything else. This makes the relative log path `logs/checks` always resolve to repo root. (Decision: added vs. reference; reference relied on compose `working_dir`.)
4. Constants (readonly): `CHECK_LOG_DIR="logs/checks"`. No `FORCE_FAIL` constant, no `FORCE_FAIL` logic anywhere (removed from reference; not in Wave 0 TODO).
5. Helper functions (exact names): `utc_log_suffix`, `log_line`, `run_check`, `main`.
6. Check order, exact, in `main`:
   - `run_check fmt-check cargo fmt --check`
   - `run_check check cargo check --locked`
   - `run_check test cargo test --locked`
   - `run_check clippy cargo clippy --locked -- -D warnings`
   The check names (`fmt-check`, `check`, `test`, `clippy`) are fixed; do not rename.
7. Every check runs regardless of earlier failures (no `set -e`, no early return inside the loop of checks).
8. Cargo output for each check is appended to the run log file (not to the console): redirect form `"$@" >> "$dev_checks_log_file" 2>&1`. Decision rationale: keeps console output to the harness lines only, and the full cargo output is preserved as evidence in `logs/checks/` (the MCP may drop cargo stderr). Do NOT use a pipe to `tee` for cargo output (would need `pipefail`, not POSIX-portable).
9. Per-check console+log line, exactly one per check, format:
   - PASS: `PASS <check_name> exit=<code> (<seconds> s)`
   - FAIL: `FAIL <check_name> exit=<code> (<seconds> s)`
   - `<seconds>` = integer, computed with `date +%s` before and after the command. Exit code = the real `$?` of the cargo command (no overrides).
   - No other per-check lines. No `==>` banner lines (reference had them; removed to keep the output contract to exactly one result line per check).
10. Failure counter variable `dev_checks_failed` starts at `0` in `main`, incremented only on non-zero exit, via `dev_checks_failed=$((dev_checks_failed + 1))`.
11. Log file: created in `main` as `logs/checks/dev-checks-<UTC>.log` where `<UTC>` = `date -u +"%Y%m%dT%H%M%SZ"` (function `utc_log_suffix`). Created empty with `: > "$dev_checks_log_file"`.
12. `main` first line after `set -u`/cd: `mkdir -p "$CHECK_LOG_DIR" || exit 1`.
13. Start line (console + log): `dev-checks starting; log file: <path>`.
14. Final:
    - If `dev_checks_failed` = 0: log+print `ALL CHECKS PASSED`, `exit 0`.
    - Else: log+print `<N> CHECK(S) FAILED` (N = the number, literal text `CHECK(S)`), `exit 1`.
15. `log_line` prints the argument to stdout AND appends it to the log: `printf '%s\n' "$1" | tee -a "$dev_checks_log_file"`.
16. The script must never write to any source file, never run `cargo fmt` without `--check`, never run `cargo fix`, never run `cargo update`. `--locked` on check/test/clippy guarantees `Cargo.lock` is not rewritten (cargo errors instead).
17. Header comment: max 4 comment lines, English, describing: purpose; invocation (`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`); "every check runs even if earlier ones fail"; "never modifies source files". No commented-out code.
18. Length: ≈55 lines (limit 200). Each function body < 50 lines. Max nesting depth: 1 `if` inside a function (within limit).
19. Indentation: 2 spaces. LF newlines only. Final newline present.
20. Quote every variable expansion (`"$var"`). Use descriptive names (`check_exit_code`, `check_duration_seconds`, `dev_checks_log_file`, `dev_checks_failed`).

### 5.3 Exact file content to write

Write this content with the `write` tool to `C:\repo\multi-time-counter\scripts\dev-checks.sh`. It is the complete target, derived from §5.2. Do not add anything beyond it.

```sh
#!/bin/sh
# Dev checks harness for TempusDeck.
# Invocation (inside the container, project root as working dir):
#   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
# Every check runs even if earlier ones fail. This script never modifies source files.

set -u

readonly CHECK_LOG_DIR="logs/checks"

cd "$(dirname "$0")/.." || exit 1

utc_log_suffix() {
  date -u +"%Y%m%dT%H%M%SZ"
}

log_line() {
  printf '%s\n' "$1" | tee -a "$dev_checks_log_file"
}

run_check() {
  check_name="$1"
  shift
  check_start_seconds=$(date +%s)
  "$@" >> "$dev_checks_log_file" 2>&1
  check_exit_code=$?
  check_duration_seconds=$(( $(date +%s) - check_start_seconds ))
  if [ "$check_exit_code" -eq 0 ]; then
    log_line "PASS $check_name exit=$check_exit_code ($check_duration_seconds s)"
  else
    dev_checks_failed=$((dev_checks_failed + 1))
    log_line "FAIL $check_name exit=$check_exit_code ($check_duration_seconds s)"
  fi
}

main() {
  mkdir -p "$CHECK_LOG_DIR" || exit 1
  dev_checks_log_file="$CHECK_LOG_DIR/dev-checks-$(utc_log_suffix).log"
  : > "$dev_checks_log_file" || exit 1
  dev_checks_failed=0
  log_line "dev-checks starting; log file: $dev_checks_log_file"
  run_check fmt-check cargo fmt --check
  run_check check cargo check --locked
  run_check test cargo test --locked
  run_check clippy cargo clippy --locked -- -D warnings
  if [ "$dev_checks_failed" -eq 0 ]; then
    log_line "ALL CHECKS PASSED"
    exit 0
  fi
  log_line "$dev_checks_failed CHECK(S) FAILED"
  exit 1
}

main "$@"
```

Notes for the implementer (no judgment allowed):
- The `--` in the clippy line is a literal argument passed through `run_check` to cargo. Do not remove it.
- `dev_checks_failed` is initialized inside `main` before the first `run_check` call. Do not move it.
- Do not add any `FORCE_FAIL` text.

## 6. Verification (before staging)

- V1: Read back `scripts/dev-checks.sh` with the `read` tool. Check against §5.2 items 1–20 one by one. Any mismatch → fix with `edit` (not rewrite) and re-check.
- V2: Confirm line endings of the new files on disk: `git ls-files --eol` will NOT list untracked files, so this is checked after staging (step D2).
- V3 (parse-only, NOT a container run): via `alpine-vm` MCP:
  1. Call `vm_status`. Must report running and SSH-reachable.
  2. `vm_run_command` with command: `sh -n /multi-time-counter/scripts/dev-checks.sh`
  - Expected: `exitCode` 0, no stdout/stderr. `sh -n` only parses; it does not execute cargo or docker.
  - If `/multi-time-counter` does not contain `scripts/dev-checks.sh` on the VM share, STOP and return to caller (share mirror issue; do not work around it).

## 7. Git step D — stage, verify, commit feature

- D1: Stage by name ONLY (never `git add -A` or `git add .`):
  - `git -C C:\repo\multi-time-counter add .gitattributes scripts/dev-checks.sh`
- D2: EOL verification (mandatory):
  - `git -C C:\repo\multi-time-counter ls-files --eol -- scripts/dev-checks.sh .gitattributes`
  - Expected: both lines start with `i/lf` and `w/lf`; `.gitattributes` shows `attr/` empty; `scripts/dev-checks.sh` shows `attr/text eol=lf`.
  - If any `w/crlf` appears: re-write the file with `write` using LF-only content (copy §5.3 exactly / §4.2 exactly), then `git add` the same path again, then repeat D2. Do NOT run `git add --renormalize` (not needed for new files; it would touch unrelated tracked files).
  - If `i/crlf` appears: STOP and return to caller.
- D3: Attribute verification:
  - `git -C C:\repo\multi-time-counter check-attr -a -- scripts/dev-checks.sh`
  - Expected output includes `scripts/dev-checks.sh: text: set` and `scripts/dev-checks.sh: eol: lf`.
- D4: Staged-set verification:
  - `git -C C:\repo\multi-time-counter diff --cached --name-only`
  - Expected output EXACTLY two lines: `.gitattributes` and `scripts/dev-checks.sh`.
  - Any other path (e.g. `logs/`, `.git-credentials`, `.kilo/...`) → `git -C C:\repo\multi-time-counter restore --staged <path>` for that path only, then re-check. Never force-add ignored files.
- D5: Commit:
  - `git -C C:\repo\multi-time-counter commit -m "feat: add dev-checks harness script and LF pin for shell scripts"`
- D6: Post-commit verification:
  - `git -C C:\repo\multi-time-counter show --stat HEAD` → exactly 2 files: `.gitattributes`, `scripts/dev-checks.sh`.
  - `git -C C:\repo\multi-time-counter ls-files --eol -- scripts/dev-checks.sh .gitattributes` → `i/lf w/lf` for both.
  - `git -C C:\repo\multi-time-counter status --short` → empty.

## 8. Push policy

- NO `git push` in this task. Push to `origin` is restricted to Step 5 (TODO File Completion). Never push to `base-project`.

## 9. Code review (4.3 — executed by caller, not this step)

- code-reviewer checklist for the produced script:
  - Matches §5.2 items 1–20 exactly; no FORCE_FAIL; no bashisms; LF only.
  - Exit codes: 0 only when `dev_checks_failed` = 0; 1 otherwise.
  - Summary text literal: `ALL CHECKS PASSED` and `<N> CHECK(S) FAILED`.
  - No source-modifying command present.
- code-simplifier: no further simplification expected; any change beyond §5.3 → new plan, not inline edit.

## 10. Documentation (4.4 — none in Task 3)

- No doc edits in Task 3. `docs/build.md`, README build section and `.agent/project-structure.md` updates belong to Task 5. Do NOT edit them now.

## 11. Known out-of-scope observations (do NOT act on)

- Many tracked files are `w/crlf` in the worktree (e.g. `AGENTS.md`, `.kilo/rules/*`, `.gitignore`). Out of scope for Task 3; do not renormalize or touch them. Report only if asked.
- `.git-credentials` exists in repo root and is gitignored. Never stage it.

## 12. Plan-vs-TODO compliance check (architect self-review)

| TODO Task 3 requirement | Covered by |
|---|---|
| `scripts/dev-checks.sh`, POSIX sh, LF | §5.2 items 1, 19; §5.3; §7 D2 |
| Order: fmt --check, check --locked, test --locked, clippy --locked -- -D warnings | §5.2 item 6 |
| Every check runs even if earlier fail | §5.2 item 7 |
| One `PASS|FAIL <name> exit=<code> (<n> s)` per check | §5.2 items 9, 10 |
| Final `ALL CHECKS PASSED` / `N CHECK(S) FAILED` | §5.2 item 14 |
| UTC-timestamped log under `logs/checks/` | §5.2 items 4, 11, 12 |
| Never modifies source files | §5.2 item 16 |
| `.gitattributes` pins `*.sh text eol=lf` | §4 |
| Script committed with LF | §7 D2, D6 |
| Model on img-scroller minus FORCE_FAIL | §5.2 items 4, 8; §5.3 |
| No container runs in Task 3 | §6 V3 is parse-only on VM (no docker/cargo); flagged |
| POSIX-only, files <200 lines | §5.2 items 1, 18 |
| No commit/push beyond Task 3 scope | §3, §7, §8 |

## 13. Final report contract for the implementer (return to caller)

- Done: list of commits (plan commit hash, feature commit hash), files created, verification results (D2, D3, D4, D6, V3 exit code).
- Not done: 4.3 review, 4.4 docs, 4.6 `[DONE]` marking, Task 4 container run, push.
- Any STOP condition hit: state which P/V/D check and the observed output.
