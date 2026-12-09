# Building and Checking the Project in the Container (Alpine VM)

All Rust and Cargo commands for this project run **inside a Linux Docker container on the
Alpine VM**. The host machine that runs the AI agents needs **no Rust or Cargo**.

This page covers container dev checks only. It is **NOT** a Windows release-build guide; the
`.exe` cross-build arrives in Wave 6.

## Table of Contents

- [Prerequisites](#prerequisites)
- [One-time image build](#one-time-image-build)
- [Running the dev-check harness](#running-the-dev-check-harness)
  - [Expected output semantics](#expected-output-semantics)
  - [Checks log](#checks-log)
- [Per-check fallback commands](#per-check-fallback-commands)
- [Repository shape after a run](#repository-shape-after-a-run)
- [Lockfile policy](#lockfile-policy)
- [Shell-script line endings](#shell-script-line-endings)
- [Container user and the VM share](#container-user-and-the-vm-share)
- [alpine-vm MCP usage notes](#alpine-vm-mcp-usage-notes)
- [Validation stance](#validation-stance)

## Prerequisites

- The Alpine VM is running and the project is shared at `/multi-time-counter` on the VM.
  Files edited on the host appear on the VM.
- Docker with the Compose plugin is available ONLY on the VM, never on the host.
- AI agents reach the VM through the `alpine-vm` MCP. Call `vm_status` first; proceed only
  if the VM is running and SSH-reachable.

## One-time image build

```text
docker compose -f /multi-time-counter/docker-compose.yml build rust
```

This builds the image `tempusdeck-rust:latest` from the pinned base `rust:1.99.1-bookworm`.
The image contains:

- the `rustfmt` and `clippy` components;
- the MinGW-w64 x86_64 GNU cross toolchain (the `gcc-mingw-w64-x86-64` apt package, which
  provides `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-objdump`);
- the `x86_64-pc-windows-gnu` Rust target.

Rebuild only after a `Dockerfile` change. The base tag is pinned; changing the Rust toolchain
version is a plan-gated decision.

## Running the dev-check harness

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Checks run in this fixed order, and every check runs even if an earlier one fails:

1. `cargo fmt --check` (result name `fmt-check`)
2. `cargo check --locked` (name `check`)
3. `cargo test --locked` (name `test`)
4. `cargo clippy --locked -- -D warnings` (name `clippy`)

### Expected output semantics

- First console line: `dev-checks starting; log file: logs/checks/dev-checks-<UTC>.log`. Use
  the printed path as authoritative.
- One line per check: `PASS <name> exit=<code> (<n> s)` or `FAIL <name> exit=<code> (<n> s)`.
- Last line: `ALL CHECKS PASSED` with script exit code `0`, or `<N> CHECK(S) FAILED` with
  script exit code `1`.
- Cargo output (warnings, errors, test output) is NOT printed to the console. It is written
  only to the log file. A console without cargo text is normal, not a failure.
- The script never modifies source files and never applies `cargo fmt` fixes.
- The exit code is the authoritative result.

### Checks log

- Each run writes `logs/checks/dev-checks-<YYYYMMDDTHHMMSSZ>.log` (UTC timestamp) under the
  project root.
- The `logs/` folder is gitignored; logs are never staged.
- Read a log through the MCP: list with `ls /multi-time-counter/logs/checks`, then
  `cat /multi-time-counter/logs/checks/<file>`.

## Per-check fallback commands

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt --check
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo check --locked
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo test --locked
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo clippy --locked -- -D warnings
```

These run one check directly. Cargo output goes to the console, no log file is written, and
no `PASS|FAIL` lines are printed.

## Repository shape after a run

Build artifacts go to the Docker named volume `tempusdeck-target`, mounted at `/cargo-target`
(`CARGO_TARGET_DIR=/cargo-target`). No `target/` folder must appear in the project root.

Check that the volume exists:

```text
docker volume inspect tempusdeck-target --format {{.Name}}
```

Expected output: `tempusdeck-target`. A `target/` entry in the project root means the
environment variable was lost; treat it as a configuration problem and do not commit it.

## Lockfile policy

- `Cargo.lock` is tracked in git. Never gitignore it.
- Every `cargo check`, `cargo test`, and `cargo clippy` run by the harness uses `--locked`.
  `cargo fmt` does not touch the lockfile.
- A dependency change requires a regenerated lockfile committed in the same commit as the
  matching `Cargo.toml` change.
- Review the lockfile change with `git diff --stat -- Cargo.lock` on the host before staging it.
- Never edit `Cargo.lock` by hand.

Regenerate inside the container with a non-`--locked` cargo command, for example:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo update -p <crate>
```

## Shell-script line endings

- `.gitattributes` pins `*.sh text eol=lf`. Scripts reach the container with LF endings.
- Symptom of CRLF endings: `sh` aborts with `set: Illegal option -`.
- Run the harness only after the check below shows `w/lf`.

Check the endings on the host:

```text
git ls-files --eol -- scripts/dev-checks.sh
```

Expected: `i/lf` and `w/lf` in the output. Fix when the working copy shows `w/crlf`: open
`scripts/dev-checks.sh` in the editor, set the line ending to LF, and save. Then re-run the
check; expect `w/lf`. Do NOT use `git checkout --` on this file (it discards local edits).

## Container user and the VM share

- The `rust` service runs as root (no `user:` key in `docker-compose.yml`).
- Reason: the VM share is owned `root:vboxsf`, mode `770`. A non-root UID/GID cannot read
  the share.
- Consequence: files the container writes into the project tree (for example `logs/checks/`)
  are created by root. They are gitignored, or reviewed in git when tracked.

## alpine-vm MCP usage notes

- Call `vm_status` before any VM command; proceed only if the VM is running and SSH-reachable.
- Only allowlisted prefixes are accepted: `docker`, `sh`, `apk`, `ls`, `cat`, `ps`, `df`,
  `free`, `uname`, `pwd`, `whoami`.
- The command exit code is the authoritative success signal.
- Captured output may lack cargo stderr. A missing stderr is NOT a failure signal.
- If the VM or the `/multi-time-counter` share is unavailable, STOP and report to the caller.

## Validation stance

- Validation is container-only: the compiler, formatter, linter, and tests run in the container.
- The Windows GUI runtime can never run in the container.
- Runtime and GUI validation of a produced `.exe` is an operator-run step on a real Windows
  10 or 11 machine. It is out of the agents' scope.
