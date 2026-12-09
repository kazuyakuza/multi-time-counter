# Implementation Plan — Wave 0 Task 2: Docker Build Harness (Dockerfile + docker-compose.yml)

> Step: 4.1b (Analysis & Implementation Plan) of Task 2.
> Source TODO: `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md` (Task 2).
> Global plan: `.kilo/plans/20261209-wave0-foundation-build-harness.md`.
> Branch: `feat/wave0-foundation-build-harness` (already checked out by step 2).
> Target implementer: JUNIOR developer under 50% restriction. Follow steps in order. Do NOT add anything not listed here.

## 0. Scope

IN SCOPE (exactly these 3 file changes):

1. CREATE `Dockerfile` (repo root).
2. CREATE `docker-compose.yml` (repo root).
3. MODIFY `.gitignore` (add one line: `target/`).

OUT OF SCOPE (do NOT touch):

- `.gitattributes` (Task 3), `scripts/dev-checks.sh` (Task 3), `docs/build.md` and `README.md` (Task 5), `.agent/project-structure.md` (Task 5), `Cargo.toml`, `Cargo.lock`, `src/**`, `.agent/**`, `.kilo/**`.
- Building the image, running any container, running `docker compose` (all Task 4).
- Any i686, zip, unzip, nsis, or other extra package (later waves).
- Any `.dockerignore` file (not requested by the TODO).

## 1. Decisions (encoded; do not re-decide)

| # | Topic | Decision | Reason |
|---|-------|----------|--------|
| D1 | Base image tag | `rust:1.82-bookworm` | TODO pins `rust:1.82`; `-bookworm` (Debian 12) is required because the apt package name `gcc-mingw-w64-x86-64` is taken from Debian bookworm, and it matches the reference pattern. Verified: tag `1.82-bookworm` exists on Docker Hub (last pushed 2024-11-14). |
| D2 | Rust components | `rustup component add rustfmt clippy` | Required by TODO. |
| D3 | apt packages | EXACTLY one package: `gcc-mingw-w64-x86-64` | TODO requires only the x86_64 MinGW toolchain. i686, zip, unzip, nsis are later-wave scope. |
| D4 | Rust target | `rustup target add x86_64-pc-windows-gnu` | Required by TODO. |
| D5 | Container user | Run as root. Compose service has NO `user:` key. | VM share `/multi-time-counter` is `root:vboxsf` mode 770 (vboxsf gid 103). Non-root `-u uid:gid` cannot read it. Root matches `C:\repo\img-scroller\docker-compose.yml`. |
| D6 | Build artifacts | Compose named volume `tempusdeck-target` mounted at `/cargo-target`; env `CARGO_TARGET_DIR=/cargo-target` | Keeps `target/` out of the project tree. |
| D7 | Image name | `tempusdeck-rust:latest` | TODO / global plan. |
| D8 | Named volume name | Top-level key `tempusdeck-target` with `name: tempusdeck-target` | Explicit `name:` prevents Compose from prefixing the project name (`multi-time-counter_...`). |
| D9 | .gitignore | Add `target/` under the existing `# Build artifacts (generic)` section. Nothing else. | Defensive; `dist/` and `logs/` already covered. |
| D10 | Commit | ONE commit containing the 3 files | Single logical change (build harness). |
| D11 | Line endings | LF for all 3 files | Dockerfile/compose with CRLF can break `RUN` lines. |

## 2. File 1 — `Dockerfile` (create at repo root)

Path: `C:\repo\multi-time-counter\Dockerfile`

Create the file with EXACTLY this content (LF line endings, final newline present, no trailing spaces):

```
# TempusDeck container build harness (dev checks + Windows x86_64 GNU cross-build).
# Rust 1.82 toolchain line on Debian bookworm (apt packages below come from Debian).
FROM rust:1.82-bookworm

# Lint/format components on the default toolchain shipped in the base image.
RUN rustup component add rustfmt clippy

# MinGW-w64 x86-64 GNU cross toolchain:
# x86_64-w64-mingw32-gcc is the linker backend for x86_64-pc-windows-gnu;
# x86_64-w64-mingw32-objdump (via the package's binutils dependency) backs the Windows import audit.
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 && rm -rf /var/lib/apt/lists/*

# Windows x64 cross-compilation target on the same default toolchain.
RUN rustup target add x86_64-pc-windows-gnu
```

Rules for this file:
- Exactly 4 instructions: `FROM`, 3 `RUN`. No `COPY`, no `WORKDIR`, no `ENV`, no `USER`, no `CMD`, no `ENTRYPOINT`.
- Do not add any `apt-get` package other than `gcc-mingw-w64-x86-64`.
- Keep the `apt-get update && ... && rm -rf /var/lib/apt/lists/*` on ONE line (single layer).

## 3. File 2 — `docker-compose.yml` (create at repo root)

Path: `C:\repo\multi-time-counter\docker-compose.yml`

Create the file with EXACTLY this content (LF line endings, final newline present, 2-space indentation, no tabs):

```
services:
  # Runs as root (no user: key) because the VM share is root:vboxsf mode 770; a non-root uid cannot read it.
  rust:
    image: tempusdeck-rust:latest
    build:
      context: .
      dockerfile: Dockerfile
    working_dir: /multi-time-counter
    volumes:
      - /multi-time-counter:/multi-time-counter
      - tempusdeck-target:/cargo-target
    environment:
      CARGO_TARGET_DIR: /cargo-target

volumes:
  tempusdeck-target:
    name: tempusdeck-target
```

Rules for this file:
- Service name MUST be `rust` (the TODO commands reference `run --rm rust`).
- Bind source `/multi-time-counter` is a VM path. The compose file is only ever run on the VM (`docker compose -f /multi-time-counter/docker-compose.yml ...`). Do NOT change it to a Windows path.
- Do NOT add a `user:` key, `privileged`, `command`, `entrypoint`, `ports`, `networks`, or `env_file`.
- Do NOT add `version:` (obsolete in Compose v2).

## 4. File 3 — `.gitignore` (modify)

Path: `C:\repo\multi-time-counter\.gitignore`

Current section (lines 29-31, verified):

```
# Build artifacts (generic)
build/
dist/
```

Change it to (add ONE line `target/` directly after `dist/`):

```
# Build artifacts (generic)
build/
dist/
target/
```

Edit with the `edit` tool:
- filePath: `C:\repo\multi-time-counter\.gitignore`
- oldString: `build/\ndist/\n` written as two real lines `build/` and `dist/` (use the actual line breaks, not the literal backslash-n characters)
- newString: the same two lines plus `target/` on a third line.

Do not change any other line of `.gitignore`.

## 5. Steps (execute in order)

### Step A — Preflight (read-only, host)

1. Run `git status` in `C:\repo\multi-time-counter`.
   - Expected: branch `feat/wave0-foundation-build-harness`; untracked/modified files are ONLY the expected ones. `Dockerfile` and `docker-compose.yml` must NOT exist yet.
   - If `Dockerfile` or `docker-compose.yml` already exists with different content, STOP and return a question to the caller. Do not overwrite.
2. Run `git branch --show-current`. Expected output: `feat/wave0-foundation-build-harness`. If different, STOP and return a question to the caller.
3. Read `C:\repo\multi-time-counter\.gitignore` and confirm lines 29-31 match Section 4 "Current section". If not, STOP and return a question.

### Step B — Create `Dockerfile`

4. Create `C:\repo\multi-time-counter\Dockerfile` with the exact content of Section 2 (use the `write` tool; content must contain real newlines).
5. Read it back with the `read` tool and confirm: 4 instructions, the apt line contains ONLY `gcc-mingw-w64-x86-64`, first instruction is `FROM rust:1.82-bookworm`.

### Step C — Create `docker-compose.yml`

6. Create `C:\repo\multi-time-counter\docker-compose.yml` with the exact content of Section 3 (`write` tool).
7. Read it back and confirm: service key is `rust`, there is no `user:` key, volume names match `tempusdeck-target` in both the service and the top-level `volumes:` block, `CARGO_TARGET_DIR: /cargo-target`.

### Step D — Modify `.gitignore`

8. Apply the `edit` from Section 4.
9. Read the file and confirm `target/` appears exactly once, directly after `dist/`, and nothing else changed.

### Step E — Pre-commit verification (host, no container)

10. Run `git add Dockerfile docker-compose.yml .gitignore`.
11. Run `git status --short`. Expected EXACTLY three lines:
    ```
    M  .gitignore
    A  Dockerfile
    A  docker-compose.yml
    ```
    If any other path is listed (e.g. `target/`, `logs/`, `.agent/...`), run `git restore --staged <path>` for that path and re-check. Do NOT force-add anything.
12. Run `git ls-files --eol Dockerfile docker-compose.yml .gitignore`.
    - Expected: `i/lf` for every file (and `w/lf` for the worktree copy of each file). If `i/crlf` or `w/crlf` appears, STOP and return a question to the caller (do not commit).
13. Run `git diff --cached -- .gitignore`. Expected: exactly one added line `+target/`.
14. Read `.gitignore` for the `# Gitignore Compliance` rule: confirm none of the 3 staged files matches any `.gitignore` pattern. (Expected: none match.)

### Step F — Commit (single commit on the feature branch)

15. Run `git log --oneline -10` and check the message style of existing commits. Use this message (lowercase imperative sentence, no prefix unless the existing history clearly uses one; if history uses prefixes such as `feat:`, use `feat: add container build harness for Rust and Windows cross-build` instead):
    ```
    Add container build harness (Dockerfile and docker-compose.yml)
    ```
16. Run `git commit -m "Add container build harness (Dockerfile and docker-compose.yml)"`.
    - Do NOT use `--no-verify`. Do NOT amend. If the commit fails, fix the cause and create a NEW commit.
17. Run `git show --stat HEAD`. Expected: exactly the 3 files above.
18. Run `git status --short`. Expected: empty output (clean tree). Any remaining entry must be reported to the caller.

### Step G — Do NOT push

19. Do NOT run `git push`. Push happens in Step 5 of the Critical Workflow (only to `origin`). Not part of this task.

## 6. Handoff notes for Task 4 (NOT executed in Task 2; recorded for the Task 4 implementer)

Task 4 (container build) must, before running the harness:

a. `vm_status` first.
b. Validate compose file syntax on the VM: `docker compose -f /multi-time-counter/docker-compose.yml config`. Expected: exit 0 and the output shows `tempusdeck-target` volume and no `user:` line.
c. Build: `docker compose -f /multi-time-counter/docker-compose.yml build rust`.
d. Tool presence check (run each as a separate command, not chained):
   - `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust x86_64-w64-mingw32-gcc --version`
   - `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust x86_64-w64-mingw32-objdump --version`
   - `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust rustup target list --installed`
     Expected: `x86_64-pc-windows-gnu` listed; `rustup component list --installed` shows `rustfmt` and `clippy`.
   - If `x86_64-w64-mingw32-objdump` is NOT found: STOP and return a question to the caller. Do NOT add `binutils-mingw-w64-x86-64` (or any other package) on your own. (Debian dependency of `gcc-mingw-w64-x86-64` was NOT verified online in 4.1b: packages.debian.org and sources.debian.org returned HTTP 429.)
e. Confirm `Cargo.lock` remains tracked and no `target/` dir appears in `/multi-time-counter` after the run.

## 7. Verification matrix (Task 2 acceptance)

| Check | How | Expected |
|-------|-----|----------|
| 3 files only changed | Step E.11 | exactly `M .gitignore`, `A Dockerfile`, `A docker-compose.yml` |
| Dockerfile base | Step B.5 | `FROM rust:1.82-bookworm` |
| Dockerfile apt scope | Step B.5 | only `gcc-mingw-w64-x86-64` |
| Dockerfile target + components | Step B.5 | `rustup component add rustfmt clippy`, `rustup target add x86_64-pc-windows-gnu` |
| Compose service | Step C.7 | service `rust`, image `tempusdeck-rust:latest`, `working_dir: /multi-time-counter` |
| Compose volumes | Step C.7 | `/multi-time-counter:/multi-time-counter`, `tempusdeck-target:/cargo-target`, top-level `name: tempusdeck-target` |
| Compose env | Step C.7 | `CARGO_TARGET_DIR: /cargo-target` |
| No `user:` key | Step C.7 | absent |
| LF endings | Step E.12 | `i/lf` for all 3 files |
| `.gitignore` | Step D.9 / E.13 | one added line `target/` |
| No image build / no container run in Task 2 | process | none executed |

## 8. Git handling summary

- Branch: stay on `feat/wave0-foundation-build-harness`. No branch switch, no merge, no push.
- Staging: only the 3 files. Never `git add .`.
- Commit: 1 commit, message per Step F.15. No amend, no `--no-verify`, no force.
- Remote: none touched in this task (Git Remote Safety rule).

## 9. Open items for the caller (not decided by this plan)

1. Build context: compose `build.context: .` sends the whole repo to the Docker daemon (including `.git/`, `.agent/`). The Dockerfile has no `COPY`, so this is only transfer overhead. A `.dockerignore` would fix it, but the TODO does not ask for one. Caller decides whether to add it (outside Task 2 scope as written).
2. Base tag is the minor line `1.82-bookworm` (matches the TODO). A patch-level pin (`1.82.0-bookworm`) is stricter and is NOT chosen here; caller decides if required.
3. Debian package dependency (`gcc-mingw-w64-x86-64` -> objdump) is unverified online; verified only at Task 4 runtime (Section 6.d).
4. Container-side file ownership: files created by root in the container under the VM share will be root-owned on the VM share. Expected and accepted for this harness (matches img-scroller). Caller may document it in Task 5.
