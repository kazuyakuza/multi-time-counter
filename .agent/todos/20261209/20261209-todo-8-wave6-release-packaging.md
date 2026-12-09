# Wave 6 — Windows Release Build, Packaging & MVP Finalization

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Reference pattern and limits:
> `C:\repo\img-scroller\docs\build-windows.md` and the
> [`rust-youtube-streamer` README](https://github.com/kazuyakuza/rust-youtube-streamer)
> section "Release Build (Windows .exe)".
> Depends on: Wave 5 (all core requirements implemented). **This wave completes the
> MVP milestone (v1.0.0) — the first version allowed into `CHANGELOG.md`.**

## Tasks

### Task 1: Windows .exe cross-build script

- Create `scripts/build-windows.sh` (POSIX sh, LF): cross-compiles
  `x86_64-pc-windows-gnu` inside the container via
  `cargo build --release --locked --target x86_64-pc-windows-gnu`; installs the
  exe atomically (`.part` + rename) to `dist/windows-x64/tempusdeck.exe`
  (`dist/` gitignored); typed failure lines with a stable prefix; a failed run
  never deletes a previous artifact.
- Runtime DLLs: GNU runtime statically linked — verify with an import audit
  (`x86_64-w64-mingw32-objdump -x`) recording the OBSERVED DLL list in the script
  constants and docs (never copied from another project).

### Task 2: Build-windows documentation

- Create `docs/build-windows.md`: prerequisites (image built once), invocation,
  output path, overwrite/rebuild behavior, typed failure table, toolchain/target
  notes, import-audit section, validation stance (cross-compilation does NOT
  validate native Windows runtime behavior — the `.exe` must be tested by the
  operator on a real Windows machine), lockfile policy.
- Update `README.md` release section.

### Task 3: Portable zip packaging (optional-if-decided; default: simple zip)

- Create `scripts/package-windows.sh`: one flat zip per architecture from the
  built exe + LICENSE + README excerpt, e.g.
  `dist/TempusDeck-<version>-windows-x64.zip` (version read dynamically from
  `Cargo.toml`); never committed; typed failures like the build script.
- NOTE to planner session running this wave: confirm with the user whether an
  installer (NSIS) is wanted post-MVP; the zip alone is the MVP baseline.

### Task 4: Operator validation pass

- Produce `docs/operator-validation.md`: a short manual checklist for the user to
  run the `.exe` on real Windows (launch, create/pause/resume/stop timers, backdate,
  info window, settings, close-while-running behavior, reopen recompute, rate mode)
  and record results; agent-side runtime execution is impossible (container-only
  validation).
- The wave session MUST pause for the operator to validate before declaring MVP.

### Task 5: MVP version + changelog (FIRST changelog entry — only after Task 4 passes)

- Bump version to `1.0.0` in `Cargo.toml` (commit `chore: bump version to 1.0.0`).
- Add the FIRST `CHANGELOG.md` entry under `## [1.0.0] - <date>` (`### Added`:
  MVP feature summary). This is the single point in the project where the changelog
  goes from empty to populated; all future entries follow Keep a Changelog format.
- Final wave commit, merge feature branch to `main`, push to `origin` (only
  `origin`; never `base-project`) — coordinate with the user at step 5.
