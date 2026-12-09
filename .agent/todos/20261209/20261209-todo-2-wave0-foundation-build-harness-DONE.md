# Wave 0 — Foundation & Container Build Harness

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM. The host machine that runs the AI agents does NOT
> need Rust or Cargo installed.
> Prerequisites: Alpine VM running, project shared at `/multi-time-counter` on the VM;
> Docker with the Compose plugin available ONLY on the VM; AI agents access the VM
> through the `alpine-vm` MCP — call `vm_status` first, then run commands (allowlisted
> prefixes only). Reference pattern: `C:\repo\img-scroller\` (`docker-compose.yml`,
> `scripts/dev-checks.sh`, `docs/build.md`) and the
> [`rust-youtube-streamer` README](https://github.com/kazuyakuza/rust-youtube-streamer)
> sections "Build Checks (Docker via Alpine VM)" and "Release Build (Windows .exe)".
> Depends on: nothing (first wave). MVP milestone: v1.0.0 (Wave 6).

## Tasks

### Task 1: Cargo project skeleton and initial version [DONE]

- Create `Cargo.toml`: package name `tempusdeck`, version `0.1.0`, edition `2021`
  (pinned toolchain 1.82 does not support edition 2024).
- Add dependencies (initial set, from Wave 0): `eframe`/`egui` (latest versions
  compatible with the pinned toolchain — verify via Context7/registry during the
  wave session), plus `rusqlite` with the `bundled` feature (used from Wave 1;
  adding early validates the C build in the container).
- Create `src/main.rs`: minimal `eframe` app showing a "TempusDeck" placeholder
  window (full shell is Wave 2) — enough to validate the GUI dependency chain
  compiles and cross-links inside the container.
- Commit `Cargo.lock` (tracked; never gitignored).

### Task 2: Docker build harness (Dockerfile + docker-compose.yml) [DONE]

- Create `Dockerfile` (repo root): base `rust:1.82`; add components `rustfmt` and
  `clippy`; add MinGW-w64 x86_64 cross toolchain (includes `x86_64-w64-mingw32-gcc`
  and `x86_64-w64-mingw32-objdump`) and the `x86_64-pc-windows-gnu` rustup target.
- Create `docker-compose.yml`: service `rust` using the image; working dir
  `/multi-time-counter` (VM share path); volume mount of the project; environment
  `CARGO_TARGET_DIR` pointing to a Docker named volume (e.g.
  `tempusdeck-target`) so no `target/` appears in the project root.
- Update `.gitignore` if needed for build outputs (`dist/` already covered) and
  `logs/` (already covered).

### Task 3: Dev-checks harness script [DONE]

- Create `scripts/dev-checks.sh` (POSIX sh, LF line endings): runs in order
  `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`,
  `cargo clippy --locked -- -D warnings`; every check runs even if earlier ones
  fail; prints one `PASS|FAIL <name> exit=<code> (<n> s)` line per check and a
  final `ALL CHECKS PASSED` / `N CHECK(S) FAILED` summary; writes a UTC-timestamped
  log under `logs/checks/`; never modifies source files.
- Create `.gitattributes` pinning `*.sh text eol=lf` (CRLF breaks `sh` in the
  container) and ensure the script is committed with LF.

### Task 4: Validate the harness end-to-end in the container [DONE]

- Build the image once:
  `docker compose -f /multi-time-counter/docker-compose.yml build rust`.
- Run the harness:
  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  — must end `ALL CHECKS PASSED` with exit 0.
- MCP note: cargo's stderr may not appear in captured output; the exit code is the
  authoritative evidence.

### Task 5: Build documentation [DONE]

- Create `docs/build.md`: prerequisites (VM share `/multi-time-counter`, Docker on
  the VM, alpine-vm MCP usage), one-time image build, dev-checks invocation and
  output semantics, per-check fallback commands, validation stance
  (container-only; Windows runtime is operator-run), lockfile policy, shell
  line-endings note. Model on `C:\repo\img-scroller\docs\build.md`.
- Update `README.md` build section links and `.agent/project-structure.md`.
