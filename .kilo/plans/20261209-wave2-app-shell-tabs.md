# Global Plan — Wave 2: egui App Shell & Tabs

> Source TODO: `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`
> Format: Pattern C (`# Title` → `## Tasks` → `### Heading`) — 5 tasks.
> Date: 2026-12-09. Branch baseline: `main` @ `1908267`, clean tree.
> **This wave is FRONT-END RELATED** (egui UI): tasks 1–5 use the 4.1a/4.5a frontend-specialist sub-steps.

## Environment & Execution Constraints (applies to every step)

- Host (Windows) has **no Rust/Cargo**. All Rust/Cargo commands run inside the
  Docker container on the Alpine VM via the `alpine-vm` MCP:
  - Always call `alpine-vm_vm_status` first.
  - Gate command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  - VM share `/multi-time-counter`; container pin `rust:1.99.1-bookworm`; exit code is authoritative (stderr may be missing); logs under `logs/checks/` (gitignored).
- If a sub-agent lacks `alpine-vm` MCP tools, it writes the code and returns
  "gate run requested"; the Planner runs the gate and feeds results back.
- Gate (`ALL CHECKS PASSED`) is required after every implementation/fix step
  that touches `src/`, before its 4.3 review and before 4.6 completion.

## Global Pre-Analysis

### Where Wave 1 left the hooks for Wave 2

- Domain: `Timer::start(TimerStartRequest)` creates directly in `running`
  (creation IS the start action); backdating via `InitialOffset` exists but UI
  backdating input arrives in Wave 3 (creation uses offset 0 for now).
- Elapsed: `elapsed_seconds(timer, now)` recomputed from stored timestamps —
  this is what the live tick renders each frame.
- Persistence: `TimerRepository` (save / load_by_id / list_by_state /
  apply_transition), caller-supplied `Connection`; **data-dir resolution is
  Wave 2** (app boot must open/create the SQLite file in a stable per-user
  location and pass a `Connection` to the repos).
- Timezone: `TimerStartRequest` takes a caller-supplied timezone String —
  Wave 2 must read the machine's local IANA timezone at app boot (std: `iana_time_zone`
  crate is NOT in deps; std has no stable tz API → decision below).
- Repo API is synchronous `rusqlite`; egui is immediate-mode single-thread →
  UI holds a `Connection` + repos in the `eframe::App` and calls them directly
  in the UI thread (no async needed for v1 local SQLite).
- Gate harness: `scripts/dev-checks.sh` (fmt-check, check, test, clippy) —
  any `src/` change must pass it. Reference egui project: `C:\repo\img-scroller\`.

### Key Technical & Architecture Decisions (encoded here, not left to implementers)

1. **D1 — eframe app structure**: `src/app/` new module. `main.rs` builds
   `NativeOptions` (fixed title "TempusDeck", resizable) and runs
   `run_native` with `TempusDeckApp::new(cc)`; `TempusDeckApp` implements
   `eframe::App::update`. Wave 0 placeholder window is replaced.
2. **D2 — App state vs UI modules**: `app/` split so Wave 5 layout switching
   re-renders same content differently:
   - `app/mod.rs` — module decls + re-exports
   - `app/tempus_deck_app.rs` — `TempusDeckApp` (eframe::App impl): owns
     `Connection` + repos + in-memory timer list; `update()` renders tabs
   - `app/app_state.rs` — `AppState`: loaded `StoredTimer`s (running/stopped),
     repositories, data-dir path; methods `reload_from_db()`,
     `create_timer(name, now, timezone)`, `apply(action, id, now)`
   - `app/tabs.rs` — tab dispatch (Running | History | Settings)
   - `app/timer_card.rs` — one timer card (name, live HH:MM:SS, start ISO,
     state-valid buttons, debounce)
   - `app/debounce.rs` — `DebounceClock` (per-button `Instant` gate, few ms)
3. **D3 — Data-dir resolution** (Wave 2 boot): use `dirs`-free std approach —
   resolve via `std::env::var("APPDATA")` (Windows target) →
   `%APPDATA%\TempusDeck\tempusdeck.sqlite3`; fallback to current dir for
   non-Windows (container tests). New file `app/data_dir.rs`,
   `resolve_data_dir() -> PathBuf` (pure, testable, injected base env).
   DB opened with `Connection::open`, `apply_schema` at boot (idempotent,
   PRAGMA user_version gate already implemented).
4. **D4 — Timezone reading**: std-only. On Windows, read active tz name via
   `windows-registry`-style env? Decision: `std::env::var("TZ")` if set, else
   fall back to the literal string `"local"` is NOT acceptable (brief wants
   real tz). Pragmatic Wave 2 decision: read Windows tz through the
   `iana-time-zone` crate (tiny, no-std-friendly, Windows-supported, pure
   lookup of machine tz name) added to `[dependencies]`. Container runs
   Linux for tests — `iana-time-zone` works there too. `Cargo.toml` gains
   `iana-time-zone = "0.1"`; `--locked` gate requires committing `Cargo.lock`.
5. **D5 — Live ticking**: immediate-mode; in `update()`, for each running
   timer compute `elapsed_seconds(timer, now_unix())` with a monotonic→unix
   helper; call `ctx.request_repaint_after(Duration::from_millis(250))`
   when any timer is running (repaint-on-tick). Paused timers render frozen
   value (no repaint demand from them). `now_unix()` in `app/clock.rs` maps
   `SystemTime::now()` → `UnixSeconds` (sole system-clock call site, like
   domain's injected clock).
6. **D6 — Creation flow**: "New timer" button → `AppState::create_timer` →
   domain `Timer::start(TimerStartRequest { name: None, offset: 0, rate: None,
   now, timezone: machine tz })` → `TimerRepository::save` → reload list.
   Name default = ISO date/time string rendered from start time
   (`time::format_iso_utc`) when user name empty (Wave 2: name input arrives
   with info window in Wave 3 — creation uses the ISO default).
7. **D7 — Buttons & debounce**: card shows only state-valid actions
   (running → Pause/Stop; paused → Resume/Stop). `DebounceClock` keyed by
   (timer id, action): `allow(id, action) -> bool` and `mark_used(id, action)`;
   disabled for `BUTTON_DEBOUNCE_MS = 300` (a few hundred ms; brief says
   "a few milliseconds" — 300ms chosen to actually stop double-clicks; frozen
   constant in `debounce.rs`). Button press → `AppState::apply` →
   domain transition + `TimerRepository::apply_transition` → reload. **No
   direct DB writes from UI code** (cards/tabs never touch `Connection`).
8. **D8 — History tab read-only**: stopped timers listed from
   `list_by_state(Stopped)`; card renders name, stop ISO, final elapsed; no
   action buttons in Wave 2 (edit of name/comment is Wave 3 info window).
9. **D9 — Settings tab**: empty placeholder panel with the tab label only
   (implementation is Wave 5).
10. **D10 — Version**: stays `0.1.0` (documented Wave 1 decision: no bump
    until working MVP v1.0.0 in Wave 6). Step 3 = verify only, no change.
11. **D11 — Tests**: UI logic tested without egui: `app_state.rs` and
    `debounce.rs` are egui-free (plain Rust + injected clock seconds) with
    inline `#[cfg(test)] tests` (in-memory SQLite for app_state, like
    `persistence/tests/fixtures.rs`). egui-dependent files (tabs, card,
    tempus_deck_app) kept thin and untested (immediate-mode rendering).
    Rendering files stay under 200 lines each (max-lines rule).
12. **D12 — Docs** (Task 5): update `.agent/project-structure.md` (app/ map),
    `.agent/project-info/architecture.md` (app/ section + data flow), and add
    `docs/egui-ui-conventions.md` (tabs, card structure, debounce, gate
    reminders for future waves). Also refresh
    `.agent/project-info/context.md` at workflow close.

## Front-end flag per task (for 4.1a / 4.5a)

- Task 1: front-end ✅ — Task 2: front-end ✅ — Task 3: front-end ✅ —
  Task 4: front-end ✅ — Task 5: front-end ✅ (spec/report/docs consolidation;
  its 4.1a artifact is produced FIRST, before Tasks 1–4, per the TODO's own
  ordering instruction).

## Global Step Sequence (each = separate `task` invocation)

- Step 2: Git Feature Branch Setup => implementer
  (`feat/wave2-egui-app-shell-tabs`; commit anything unstaged first — tree is
  currently clean; switch main → new branch)
- Step 3: Version Update => implementer (verify 0.1.0, no bump per D10; no-op commit only if needed)
- Task 5(part A): 4.1a Front-end Technical Spec (produced first, covers Tasks 1–4) => frontend-specialist → `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
- Task 1: 4.1b Implementation Plan => architector (reads 4.1a spec)
- Task 1: 4.2 Implementation => implementer (branch creation is NOT allowed here; gate run required)
- Task 1: 4.3 Code Review & Simplification => code-reviewer + code-simplifier (parallel); 4.3-fix => implementer
- Task 1: 4.4 Documentation (code comments/JSDoc-style rustdoc) => docs-specialist
- Task 1: 4.5a Front-end Verification => frontend-specialist
- Task 1: 4.5b Overall Plan Adherence => architector
- Task 1: 4.6 Task Completion ([DONE] + commit) => implementer
- Task 2: 4.1b → 4.2 → 4.3 (+fix) → 4.4 → 4.5a → 4.5b → 4.6 (same sub-agent mapping as Task 1)
- Task 3: 4.1b → 4.2 → 4.3 (+fix) → 4.4 → 4.5a → 4.5b → 4.6 (same mapping)
- Task 4: 4.1b → 4.2 → 4.3 (+fix) → 4.4 → 4.5a → 4.5b → 4.6 (same mapping)
- Task 5: 4.1b Implementation Plan (verification report + docs updates scope) => architector
- Task 5: 4.2 Implementation (4.5a consolidated verification report + docs: project-structure.md, architecture.md, docs/egui-ui-conventions.md) => implementer
- Task 5: 4.3 Review & Simplification (+fix) => code-reviewer + code-simplifier → implementer
- Task 5: 4.4 Documentation => docs-specialist (final docs pass for the wave)
- Task 5: 4.5a Front-end Verification => frontend-specialist (verify spec↔implementation for the whole wave)
- Task 5: 4.5b Overall Plan Adherence => architector
- Task 5: 4.6 Task Completion ([DONE] + commit) => implementer
- Step 5: TODO File Completion => implementer (rename TODO with `-DONE`, clean tmp files, merge `feat/...` → `main`, delete feature branch, push `main` to `origin` ONLY)
- Step 6: Planner closes: refresh `.agent/project-info/context.md` summary, report to user + next-TODO handoff text

## Per-Task Pre-Analysis (short)

- **Task 1 (Main window shell)**: D1, D2, D3, D4. Replaces `main.rs`
  placeholder; `TempusDeckApp` skeleton with tab dispatch stub. Deliverable:
  app boots real eframe shell, single window, modules in place. Gate green.
- **Task 2 (Three-tab skeleton)**: D2 (`tabs.rs`), D8, D9. Tabsenum
  `Running|History|Settings`; Running lists non-stopped timers from
  `list_by_state`, History lists stopped (read-only), Settings placeholder.
  Depends on Task 1 modules. Gate green.
- **Task 3 (Create-timer + card)**: D5 (`timer_card.rs`), D6, D7. "New timer"
  action; card with name/ISO default, live HH:MM:SS, start ISO, state-valid
  buttons with debounce; wired through domain + `TimerRepository` only.
  Depends on Task 2. Gate green.
- **Task 4 (Live ticking)**: D5 repaint-on-tick via
  `request_repaint_after`; paused timers frozen. Depends on Task 3. Gate green.
- **Task 5 (Spec + verification + docs)**: spec artifact produced up-front
  (part A, before Task 1 implementation); this task's own cycle delivers the
  consolidated 4.5a verification report and the docs updates (D12).

## Risk Notes

- egui version pin: follow `Cargo.toml`/`Cargo.lock` already present
  (eframe/egui added in Wave 0); do NOT upgrade deps unless the gate forces it.
- `--locked` gate: adding `iana-time-zone` (D4) requires updating `Cargo.lock`
  inside the container (`cargo update -p` / regen via `cargo check`), then
  committing the lockfile.
- VM/Docker unavailable ⇒ gate cannot run ⇒ pause and notify user (no local
  fallback: host has no Cargo).
- Keep every `src/` file ≤ 200 lines (max-lines rule); split rendering vs
  state as per D2 to stay compliant.
