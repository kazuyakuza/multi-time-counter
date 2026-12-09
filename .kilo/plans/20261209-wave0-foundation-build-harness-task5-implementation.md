# Implementation Plan - Wave 0 Task 5: Build documentation

> Workflow step: 4.1b (analysis and implementation plan) for Task 5 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`.
> Global plan: `.kilo/plans/20261209-wave0-foundation-build-harness.md` (Task 5 pre-analysis).
> Target executor: JUNIOR developer under 50% restriction. All decisions are fixed here.
> Date: 2026-12-09. Branch: `feat/wave0-foundation-build-harness` (do NOT create or switch branches).

## 0. Executor rule (decision required, see section 9 item O1)

- Markdown rule (`.kilo/rules/markdown-generation-rule.md`): documentation files may be created or modified only by the Planner Agent and the Docs Specialist.
- Every file in this plan is a `.md` file. The Docs Specialist executes sections 3 to 6 (global plan maps Task 5 4.4 = docs-specialist).
- If the caller routes the work to the implementer instead, the caller must record an explicit rule exception first. Do NOT run the edits on the implementer's own authority.

## 1. Scope

IN SCOPE (exactly these 4 files, plus the commit sequence in section 7):
1. CREATE `docs/build.md`
2. MODIFY `README.md` (Key Technologies line, Build Environment section)
3. MODIFY `.agent/project-structure.md` (full target content in section 5)
4. MODIFY `.agent/project-info/tech.md` (3 targeted line edits plus 1 inserted paragraph, section 6)

OUT OF SCOPE (do NOT touch):
- `CHANGELOG.md` (stays empty until MVP v1.0.0)
- `.agent/todos/**` (TODO file; `[DONE]` marks belong to step 4.6, not Task 5 4.2/4.4)
- `.kilo/plans/**` (plan files; this file is the only plan artifact, see section 7 step C0)
- `.agent/project-info/context.md` (see open item O2)
- `.agent/project-info/architecture.md`, `brief.md`, `product.md`, `instructions.md`
- `Dockerfile`, `docker-compose.yml`, `scripts/dev-checks.sh`, `.gitattributes`, `.gitignore`, `Cargo.toml`, `Cargo.lock`, `src/**`
- Any Windows `.exe` build content (Wave 6). Any FORCE_FAIL content (hook does not exist in this project).
- Any `git push`. Any branch, tag, merge, or version change.

## 2. Verified facts (architector read them at 4.1b; implementer re-checks in section 8)

- Dockerfile FROM line: `FROM rust:1.99.1-bookworm`. Components added: `rustfmt`, `clippy`. apt package: `gcc-mingw-w64-x86-64`. Target: `x86_64-pc-windows-gnu`.
- docker-compose.yml: service `rust`; `image: tempusdeck-rust:latest`; `build: context .`; `working_dir: /multi-time-counter`; volumes `/multi-time-counter:/multi-time-counter` and `tempusdeck-target:/cargo-target`; env `CARGO_TARGET_DIR: /cargo-target`; named volume `tempusdeck-target` (`name: tempusdeck-target`); no `user:` key (root, reason is in the file comment on line 2).
- scripts/dev-checks.sh behavior (authoritative, documents must match it):
  - `cd`s to project root; creates `logs/checks/`; log file `logs/checks/dev-checks-<YYYYMMDDTHHMMSSZ>.log`.
  - First console line: `dev-checks starting; log file: logs/checks/dev-checks-<UTC>.log`.
  - Check order: `fmt-check` = `cargo fmt --check`; `check` = `cargo check --locked`; `test` = `cargo test --locked`; `clippy` = `cargo clippy --locked -- -D warnings`.
  - Each check's stdout and stderr go ONLY to the log file. Console and log both get the `PASS|FAIL` lines and the summary.
  - Result line: `PASS <name> exit=<code> (<n> s)` or `FAIL <name> exit=<code> (<n> s)`.
  - Summary: `ALL CHECKS PASSED` (exit 0) or `<N> CHECK(S) FAILED` (exit 1).
  - Never modifies source files. No FORCE_FAIL logic exists.
- `.gitattributes` content: `*.sh text eol=lf` (single line).
- `.gitignore` covers: `logs/`, `*.log`, `target/`, `dist/`, `build/`.
- `Cargo.toml`: `tempusdeck`, version `0.1.0`, edition `2021`, deps `eframe 0.31.1`, `egui 0.31.1`, `rusqlite 0.37.0` (features `bundled`). No `rust-version` line (removed per Task 4 plan section 13.2.1).
- `src/` contains only `main.rs`.
- `docs/` contains only `how-to-set-up-git.md` and `how-to-write-todo-files.md` (before this task).
- `Cargo.lock` is tracked. Do NOT open `Cargo.lock` (access restricted by environment). Its content is not needed for documentation.
- Validation evidence: harness passed 2026-12-09 (`ALL CHECKS PASSED`, exit 0), per Task 4 run.
- Reference doc for structure only: `C:\repo\img-scroller\docs\build.md`. Do NOT copy its FORCE_FAIL section, its i686/zip/NSIS text (Wave 7/8), or its `img-scroller` names.
- alpine-vm MCP allowed prefixes (tool description): `docker`, `sh`, `apk`, `ls`, `cat`, `ps`, `df`, `free`, `uname`, `pwd`, `whoami`.
- Stale `1.82` references to fix in scope: `README.md` lines 27 and 75; `.agent/project-structure.md` line 25; `.agent/project-info/tech.md` lines 5 and 23.

## 3. File 1 - CREATE `docs/build.md`

### 3.1 Rules for the file

- Language: English, Markdown, ASCII-only punctuation except where noted. Use real newlines (newline-prevention rule).
- Length: will exceed 100 lines, so a Table of Contents is REQUIRED (section 3.2).
- Code blocks: use fenced blocks with the `text` language tag for commands (no shell prompt prefix).
- Do NOT include: a FORCE_FAIL section, a Windows `.exe` build section, i686/zip/NSIS text, or any reference to `img-scroller` other than the one pointer in section 3.3 (optional; may be omitted).

### 3.2 Exact section order and headings

Create the file with exactly these top-level headings in this order:

1. `# Building and Checking the Project in the Container (Alpine VM)`
2. intro paragraphs (section 3.4), then `## Table of Contents`
3. `## Prerequisites`
4. `## One-time image build`
5. `## Running the dev-check harness`
   - `### Expected output semantics`
   - `### Checks log`
6. `## Per-check fallback commands`
7. `## Repository shape after a run`
8. `## Lockfile policy`
9. `## Shell-script line endings`
10. `## Container user and the VM share`
11. `## alpine-vm MCP usage notes`
12. `## Validation stance`

Table of Contents: one bullet per `##` heading and the two `###` headings, each as a Markdown link to its GitHub anchor (lowercase, spaces to `-`, punctuation dropped). Example line: `- [Prerequisites](#prerequisites)`.

### 3.3 Section content (write these facts; wording may be plain and short)

Intro paragraph (exact meaning, wording free):
- All Rust and Cargo commands for this project run inside a Linux Docker container on the Alpine VM.
- The host machine needs no Rust or Cargo.
- This page covers container dev checks only. It is NOT a Windows release-build guide; the `.exe` cross-build arrives in Wave 6.

`## Prerequisites` (bullets, exact facts):
- The Alpine VM is running and the project is shared at `/multi-time-counter` on the VM. Files edited on the host appear on the VM.
- Docker with the Compose plugin is available ONLY on the VM, never on the host.
- AI agents reach the VM through the `alpine-vm` MCP. Call `vm_status` first; proceed only if the VM is running and SSH-reachable.

`## One-time image build` - code block (exact):

    docker compose -f /multi-time-counter/docker-compose.yml build rust

Then text (exact facts):
- Builds the image `tempusdeck-rust:latest` from `rust:1.99.1-bookworm`.
- Image contents: `rustfmt` and `clippy` components; MinGW-w64 x86_64 GNU cross toolchain (`gcc-mingw-w64-x86-64` package, providing `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-objdump`); the `x86_64-pc-windows-gnu` Rust target.
- Rebuild only after a `Dockerfile` change. The base tag is pinned; changing the Rust toolchain version is a plan-gated decision.

`## Running the dev-check harness` - code block (exact):

    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh

Text (exact facts): checks run in this fixed order; every check runs even if an earlier one fails; then a numbered list:
1. `cargo fmt --check` (result name `fmt-check`)
2. `cargo check --locked` (name `check`)
3. `cargo test --locked` (name `test`)
4. `cargo clippy --locked -- -D warnings` (name `clippy`)

`### Expected output semantics` (exact facts):
- First console line: `dev-checks starting; log file: logs/checks/dev-checks-<UTC>.log`. Use the printed path as authoritative.
- One line per check: `PASS <name> exit=<code> (<n> s)` or `FAIL <name> exit=<code> (<n> s)`.
- Last line: `ALL CHECKS PASSED` with script exit code `0`, or `<N> CHECK(S) FAILED` with script exit code `1`.
- Cargo output (warnings, errors, test output) is NOT printed to the console. It is written only to the log file. A console without cargo text is normal, not a failure.
- The script never modifies source files and never applies `cargo fmt` fixes.
- Exit code is the authoritative result.

`### Checks log` (exact facts):
- Each run writes `logs/checks/dev-checks-<YYYYMMDDTHHMMSSZ>.log` (UTC timestamp) under the project root.
- The `logs/` folder is gitignored; logs are never staged.
- Read a log through the MCP: list with `ls /multi-time-counter/logs/checks`, then `cat /multi-time-counter/logs/checks/<file>`.

`## Per-check fallback commands` - one code block with these four lines (exact):

    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt --check
    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo check --locked
    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo test --locked
    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo clippy --locked -- -D warnings

Text: these run one check directly; cargo output goes to the console; no log file is written; no PASS/FAIL lines are printed.

`## Repository shape after a run` (exact facts):
- Build artifacts go to the Docker named volume `tempusdeck-target`, mounted at `/cargo-target` (`CARGO_TARGET_DIR=/cargo-target`). No `target/` folder must appear in the project root.
- Check the volume exists with the code block (exact):

    docker volume inspect tempusdeck-target --format {{.Name}}

- Expected output: `tempusdeck-target`.
- A `target/` entry in the project root means the environment variable was lost; treat it as a configuration problem and do not commit it.

`## Lockfile policy` (exact facts):
- `Cargo.lock` is tracked in git. Never gitignore it.
- Every `cargo check`, `cargo test`, and `cargo clippy` run by the harness uses `--locked`. `cargo fmt` does not touch the lockfile.
- A dependency change requires a regenerated lockfile committed in the same commit as the matching `Cargo.toml` change.
- Regenerate inside the container with a non-`--locked` cargo command, for example (exact):

    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo update -p <crate>

- Review the lockfile change with `git diff --stat -- Cargo.lock` on the host before staging it.
- Never edit `Cargo.lock` by hand.

`## Shell-script line endings` (exact facts):
- `.gitattributes` pins `*.sh text eol=lf`. Scripts reach the container with LF endings.
- Symptom of CRLF endings: `sh` aborts with `set: Illegal option -`.
- Check (host, exact command): `git ls-files --eol -- scripts/dev-checks.sh`. Expected: `i/lf` and `w/lf` in the output.
- Fix when the working copy shows `w/crlf`: open `scripts/dev-checks.sh` in the editor, set the line ending to LF, and save. Then re-run the check; expect `w/lf`. Do NOT use `git checkout --` on this file (it discards local edits).
- Run the harness only after the check shows `w/lf`.

`## Container user and the VM share` (exact facts):
- The `rust` service runs as root (no `user:` key in `docker-compose.yml`).
- Reason: the VM share is owned `root:vboxsf`, mode `770`. A non-root UID/GID cannot read the share.
- Consequence: files the container writes into the project tree (for example `logs/checks/`) are created by root. They are gitignored, or reviewed in git when tracked.

`## alpine-vm MCP usage notes` (exact facts):
- Call `vm_status` before any VM command; proceed only if the VM is running and SSH-reachable.
- Only allowlisted prefixes are accepted: `docker`, `sh`, `apk`, `ls`, `cat`, `ps`, `df`, `free`, `uname`, `pwd`, `whoami`.
- The command exit code is the authoritative success signal.
- Captured output may lack cargo stderr. A missing stderr is NOT a failure signal.
- If the VM or the `/multi-time-counter` share is unavailable, STOP and report to the caller.

`## Validation stance` (exact facts):
- Validation is container-only: compiler, formatter, linter, and tests run in the container.
- The Windows GUI runtime can never run in the container.
- Runtime and GUI validation of a produced `.exe` is an operator-run step on a real Windows 10 or 11 machine. It is out of the agents' scope.

### 3.4 Intro and TOC placement

- Intro paragraphs come right after the H1 title, before `## Table of Contents`.
- The TOC is the only content between `## Table of Contents` and `## Prerequisites`.

## 4. File 2 - MODIFY `README.md`

Read the file with the `read` tool first (required before `edit`). Make these edits with `edit`, one per block, copying the old text exactly from the read output.

### 4.1 Key Technologies, line 27

- oldString: `- **Rust** (toolchain pinned at 1.82 in the build container) — primary language.`
- newString: `- **Rust** (toolchain pinned to `rust:1.99.1-bookworm` in the build container) — primary language.`
- Keep the em dash exactly as present in the file. Do not retype the surrounding text.

### 4.2 Build Environment section (lines 67 to 83)

Replace the whole section body, from the heading line `## Build Environment (Docker via Alpine VM)` through the bullet `  [`docs/build-windows.md`](docs/build-windows.md) (planned, Wave 6).`, with this exact content (new text, real newlines):

    ## Build Environment (Docker via Alpine VM)

    All Rust/Cargo commands run **inside a Linux Docker container on the Alpine VM**.
    The host machine does **NOT** need Rust or Cargo installed.

    - Prerequisites: Alpine VM running with the project shared at `/multi-time-counter`;
      Docker + Compose plugin on the VM; AI agents use the `alpine-vm` MCP
      (`vm_status` first, then commands).
    - Container image: `tempusdeck-rust:latest`, built from `rust:1.99.1-bookworm` with
      `rustfmt` + `clippy` + MinGW-w64 x86_64 GNU toolchain + `x86_64-pc-windows-gnu` target.
    - Dev checks: `scripts/dev-checks.sh` runs `cargo fmt --check`,
      `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked --
      -D warnings` inside the container; prints one `PASS|FAIL` line per check and a
      final summary; writes a UTC-timestamped log under `logs/checks/` (gitignored).
    - Windows `.exe` cross-builds inside the container (Wave 6) to a gitignored `dist/`
      tree; runtime/GUI validation is an operator-run step on Windows.
    - Full guide: [`docs/build.md`](docs/build.md) (image build, dev checks, fallback
      commands, lockfile and line-ending policy).
    - Windows release guide: [`docs/build-windows.md`](docs/build-windows.md) (planned, Wave 6).

Rules for this block:
- Keep the existing heading text exactly (the TOC anchor `#build-environment-docker-via-alpine-vm` depends on it).
- Do not change any other section of README.md (Features, Critical Workflow, Agent Models, Status, License).
- The content above contains the words `planned` only in the Wave 6 link line.

### 4.3 Verification for README

- `grep` for `1.82` in `README.md`: zero matches.
- `grep` for `build.md` in `README.md`: matches the new link lines.

## 5. File 3 - MODIFY `.agent/project-structure.md` (full replacement)

Overwrite the whole file with this exact content (use `write` after a `read` of the current file, or replace the body via `edit`; the result must match this text):

    # Project Structure

    # Folders in src/

    (no folders yet; `src/` holds only `main.rs`, the Wave 0 placeholder eframe window)

    # Other folders

    - .agent/ - agent context: project-info/ (brief, product, architecture, tech, context, instructions), todos/ (wave TODO files), workflow indexes and this structure map
    - .kilo/ - Kilo Code integration: agents/, rules/, commands/ and plans/
    - .opencode/ - opencode integration: agents/, commands/ and opencode.json
    - docs/ - Documentation files (how-to-set-up-git.md, how-to-write-todo-files.md, build.md; planned: build-windows.md Wave 6, operator-validation.md Wave 6, egui UI conventions note Wave 2)
    - scripts/ - container dev-check harness (dev-checks.sh; LF line endings enforced by .gitattributes)

    # Root files

    - AGENTS.md - AI agent onboarding
    - README.md - project readme (TempusDeck)
    - LICENSE - MIT license (2026 kazuyakuza)
    - CHANGELOG.md - Keep a Changelog format; stays empty until MVP v1.0.0
    - .gitignore / .ignore / .kilocodeignore - exclusion lists (git, opencode ignore plugin, codebase indexing)
    - Cargo.toml - Rust package `tempusdeck` 0.1.0 (edition 2021; eframe, egui, rusqlite with bundled feature)
    - Cargo.lock - tracked lockfile; all harness cargo checks use --locked
    - Dockerfile - container image `rust:1.99.1-bookworm` with rustfmt, clippy, MinGW-w64 x86_64 and the x86_64-pc-windows-gnu target
    - docker-compose.yml - service `rust` (image tempusdeck-rust:latest); project bind mount and named volume tempusdeck-target for build artifacts
    - .gitattributes - pins `*.sh text eol=lf`

Rules for this file:
- The `# Planned (Wave 0)` section is REMOVED entirely. Its entries are now the real entries above (Cargo.toml, Cargo.lock, src/main.rs under src, Dockerfile, docker-compose.yml, scripts/dev-checks.sh, .gitattributes).
- `src/main.rs` is listed in the `# Folders in src/` section text (the line above), and not as a separate bullet, because the `src/` section format is folders-only (see O3).
- `docs/build.md` is added to the docs inventory line.
- Do not add `logs/` or `target/` (not present in the tree).

## 6. File 4 - MODIFY `.agent/project-info/tech.md`

The file contains non-ASCII characters. Use `edit` with oldString values that contain ONLY the ASCII text quoted below. Never rewrite the whole file. Never retype an em dash.

### 6.1 Line 5 (Stack bullet)

- oldString: `- **Language**: Rust (toolchain pinned at **1.82** inside the container image).`
- newString: `- **Language**: Rust (toolchain pinned at **1.99.1** via the `rust:1.99.1-bookworm` base image inside the container; img-scroller-style pin; edition 2021 kept).`

### 6.2 Decision paragraph (insert after the Target platform bullet)

- oldString: `  all Rust compilation happens in a Linux container.`
- newString: the same line, followed by one blank line, followed by this single-sentence paragraph (keep the blank line structure before the `## Build Environment` heading):

    Decision (2026-12-09): the 1.82 toolchain pin was dropped after repeated MSRV resolution failures on the Cargo 1.82 resolver (transitive crates requiring edition 2024), and the user approved a modern img-scroller-style base image, `rust:1.99.1-bookworm`; details are in `.kilo/plans/20261209-wave0-foundation-build-harness-task4-implementation.md` section 13.

Check: the old line is followed by an empty line and then `## Build Environment`. After the edit: old line, empty line, decision paragraph, empty line, `## Build Environment`. Do not leave two empty lines.

### 6.3 Line 22 (harness intro) - stale "Planned" wording

- oldString: `Planned harness (created in Wave 0, modeled on`
- newString: `Harness (created in Wave 0, modeled on`
- Reason: the harness now exists (Tasks 1 to 4 done). This is a deliberate minimal deviation from "keep everything else" (see O4).

### 6.4 Line 23 (image pin)

- oldString: `image `rust:1.82` with `rustfmt`, `clippy`,`
- newString: `image `rust:1.99.1-bookworm` with `rustfmt`, `clippy`,`
- Keep the rest of line 23 (MinGW-w64 and target text) unchanged.

### 6.5 Nothing else changes

- Do not touch `Validation Stance`, `Dependency Policy`, `Development Setup`, or the MCP notes.

## 7. Commit sequence (Task 5 4.2/4.4 output)

Commit messages follow the repo `docs:` style (see `git log`). Stage by explicit path only. Never `git add .`, `git add -A`, or `git add -f`. Do not amend. Do not use `--no-verify`. Do not push.

- C0 (only if the plan file is still untracked; caller decides, see O5): `git -C C:\repo\multi-time-counter add .kilo/plans/20261209-wave0-foundation-build-harness-task5-implementation.md` then commit `docs: add Wave 0 Task 5 implementation plan`.
- C1: `git -C C:\repo\multi-time-counter add docs/build.md` then commit `docs: add container build and dev-checks guide`.
- C2: `git -C C:\repo\multi-time-counter add README.md` then commit `docs: link build guide and update toolchain in README`.
- C3: `git -C C:\repo\multi-time-counter add .agent/project-structure.md` then commit `docs: update project structure for Wave 0 files`.
- C4: `git -C C:\repo\multi-time-counter add .agent/project-info/tech.md` then commit `docs: update tech notes for modern rust base`.

Before each commit: `git -C C:\repo\multi-time-counter status --short`; confirm only the intended path is staged. Anything under `logs/`, `target/`, or matching `.gitignore` must be unstaged with `git restore --staged <path>`.

Explicitly NOT committed in Task 5: `CHANGELOG.md`, the TODO file, `context.md`, any other plan file.

## 8. Verification (implementer or Docs Specialist; each step is required)

1. Preconditions: `git -C C:\repo\multi-time-counter branch --show-current` returns `feat/wave0-foundation-build-harness`. `git -C C:\repo\multi-time-counter status --short` shows only the four modified/new files (plus the plan file if untracked).
2. Files exist: `docs/build.md` is present. `docs/` now lists 3 files.
3. Stale-reference grep (all must hold):
   - `1.82` in `README.md`: zero matches.
   - `1.82` in `.agent/project-structure.md`: zero matches.
   - `1.82` in `docs/build.md`: zero matches.
   - `1.82` in `.agent/project-info/tech.md`: exactly one match, in the decision paragraph (section 6.2). Any other match = fix before commit.
   - `FORCE_FAIL` in `docs/build.md`: zero matches.
   - `Planned (Wave 0)` in `.agent/project-structure.md`: zero matches.
4. TOC check: every TOC link in `docs/build.md` points to an existing `##` or `###` heading.
5. Link check: relative links `docs/build.md` (from README), `docs/build-windows.md` (planned, not present; allowed only in README as stated), `.kilo/plans/...` (tech.md text only, not a link).
6. Commands in `docs/build.md` must be character-identical to the commands in section 3.3 and to `scripts/dev-checks.sh` (`fmt-check`, `check`, `test`, `clippy` names; `PASS|FAIL` format).
7. Share mirror check (MCP): `vm_status` first; then `alpine-vm_vm_run_command` with command `ls /multi-time-counter/docs` (exit 0, output contains `build.md`).
8. Diff review: `git -C C:\repo\multi-time-counter diff --stat` before commit; `git -C C:\repo\multi-time-counter diff -- .agent/project-info/tech.md` must show changes only at the lines in section 6 (mojibake in other lines must be untouched; if any unrelated line changed, `git restore` is NOT allowed to be used silently: STOP and report).

## 9. Compliance matrix and open items

### 9.1 TODO Task 5 requirement coverage

| TODO Task 5 requirement | Covered by |
|---|---|
| Create `docs/build.md` | section 3 |
| prerequisites (VM share, Docker only on VM, alpine-vm MCP usage) | section 3.3 `Prerequisites`, `alpine-vm MCP usage notes` |
| one-time image build | section 3.3 `One-time image build` |
| dev-checks invocation and output semantics | section 3.3 `Running the dev-check harness` |
| per-check fallback commands | section 3.3 `Per-check fallback commands` |
| validation stance (container-only; Windows runtime operator-run) | section 3.3 `Validation stance` |
| lockfile policy | section 3.3 `Lockfile policy` |
| shell line-endings note | section 3.3 `Shell-script line endings` |
| model on img-scroller `docs/build.md` (adapted) | sections 3.2 to 3.3 (adapted; no FORCE_FAIL; no i686/zip/NSIS) |
| TOC if over 100 lines | section 3.2, 3.4 |
| container root-user constraint note (global plan context) | section 3.3 `Container user and the VM share` |
| Update `README.md` build section links | section 4 |
| Fix stale `1.82` in README | section 4.1, 4.2 |
| Update `.agent/project-structure.md` (Planned to actual, src section, docs inventory) | section 5 |
| Update `.agent/project-info/tech.md` (1.82 to modern base, decision sentence, keep rest) | section 6 |
| Commit sequence | section 7 |
| Do not touch CHANGELOG, TODO, plan files | section 1, 7 |

### 9.2 Open items for the caller (decision needed; the plan encodes the default in brackets)

- O1: Executor of the markdown edits. [Default: Docs Specialist, per `markdown-generation-rule`. Implementer execution requires an explicit caller decision.]
- O2: `.agent/project-info/context.md` line 40 still reads `rust:1.82`. Task 4 plan section 13.2.2 assigns this reference to the closing steps. [Default: NOT touched in Task 5; caller decides whether to update it now.] `context.md` "Immediate Next Steps" and the README "Status & Roadmap" line ("Implementation is **not started**") are also stale; both are outside Task 5 scope and are NOT changed.
- O3: `.kilo/commands/project-structure.md` says only folders are documented, and the `src/` section is folders-only. The caller explicitly asked for file entries. [Default: follow the caller; file entries are kept as in section 5.]
- O4: `tech.md` line 22 "Planned harness" changed to "Harness" (section 6.3). [Default: applied; caller may revert.]
- O5: This plan file is untracked. [Default: C0 commits it before C1 only if the caller approves; otherwise it remains untracked and is NOT committed by Task 5.]
- O6: `tech.md` line 21 (MCP allowlist) lists no `apk`, while the MCP tool description includes `apk`. [Default: not changed in Task 5; `docs/build.md` lists the full tool-description list.]

## 10. Final report contract (executor to caller)

Report exactly:
- Done: files changed (path and line count), commit hashes with messages, verification results from section 8 (each step pass or fail).
- Not done: any file or item not in section 1 IN SCOPE; any O-item the caller has not decided.
- STOP events: any failed verification in section 8, any unexpected `git status` entry, any `1.82` match outside the allowed locations.
