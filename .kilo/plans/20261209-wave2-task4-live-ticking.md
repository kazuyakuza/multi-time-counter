# Task 4 Implementation Plan — Live Ticking (Wave 2)

> 4.1b plan for Task 4 of `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`
> ("Live ticking — Running timers update their elapsed readout continuously (egui
> repaint on tick); paused timers show their frozen value").
> Front-end related: implemented against the 4.1a spec
> `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (§5 live ticking;
> checklist V15/V16 rechecked in 4.5a; V18 gate here).
> Global plan: `.kilo/plans/20261209-wave2-app-shell-tabs.md` — Task 4 = D5
> (repaint-on-tick). D1–D12 are FIXED; this task adds no new architecture.
> Implementer: JUNIOR developer under 50% restriction. All structural/scope
> decisions are fixed below; do not re-decide anything. If a step is ambiguous or
> blocked, STOP and return a question to the caller.

## 0. Environment & Execution Constraints (fixed)

- Host (Windows) has **no Rust/Cargo**. All cargo/rustfmt/clippy commands run inside
  the Docker container on the Alpine VM via the `alpine-vm` MCP:
  1. ALWAYS call `alpine-vm_vm_status` first; if the VM is down, stop and report.
  2. Gate command (exit code is authoritative; stderr may be missing; logs land in
     `logs/checks/` which is gitignored — `.gitignore` line 18 `logs/`):
     ```
     docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
     ```
  3. Gate = `ALL CHECKS PASSED` in output **and exit code 0**. Required after the
     step that touches `src/`, before its commit.
  4. To run more than one shell step on the VM, compose them as a single
     `sh -c "<command>"` invocation (no chained commands outside `sh -c`).
- All `src/` files must stay ≤ 200 lines (max-lines rule), methods ≤ 50 lines,
  nesting ≤ 2 levels, methods ≤ 2 params (param-object precedent already in the
  codebase: `TimerStartRequest`, `AppStateSources`, `TabView`, `TimerCard`).
- No commented-out code, no `#[allow(dead_code)]` anywhere, self-documenting names.
- No pushes (push is restricted to workflow step 5), no TODO-file edits (4.6),
  no version changes (D10: stays 0.1.0), no new dependencies, no doc-file edits.

## 1. Preconditions (verified at HEAD before planning — re-verify before editing)

1. **Branch check (STOP if not met):**
   `git rev-parse --abbrev-ref HEAD` must print `feat/wave2-egui-app-shell-tabs`.
   If it does not, STOP and return the question to the caller.
2. `git status --porcelain` must be empty (Task 3 was committed). Untracked
   `logs/` output is acceptable only because `.gitignore` covers it — read
   `.gitignore` and confirm `logs/` (line 18) is ignored; never stage it.
3. Current file shapes this task touches (verified at HEAD):
   - `src/app/tempus_deck_app.rs` — 82 lines. `update()`:
     (a) `let mut actions = Vec::new();` → (b) `let now = now_unix();` (the ONE
     display read per frame) → (c) `egui::CentralPanel::default().show(...)` with
     `TabView { app_state, selected, now, debounce, actions }` →
     (d) `self.drain_actions(actions);`. `drain_actions` handles `CreateTimer`
     and `Apply { timer_id, action }` (per-action `now_unix()` at drain time,
     ignore-error + defensive `reload_from_db()`; T3-D3/T3-D5/T3-D12).
   - `src/app/app_state.rs` — 100 lines. Private fields `running_timers`,
     `paused_timers`, `stopped_timers: Vec<StoredTimer>`; pub getters
     `running_timers()` / `paused_timers()` / `stopped_timers()`;
     `pub(crate) reload_from_db()`. **No `has_running_timers` getter yet.**
   - `src/app/app_state_tests.rs` — 188 lines (near the 200-line ceiling; do NOT
     add tests to it — see T4-D5). Helpers: `start_request()`,
     `in_memory_repository()`, `sources(repository)`.
   - `src/app/clock.rs` — 43 lines, `now_unix()`; NOT touched by this task.
   - `src/app/tabs.rs` — 127 lines; `TabView` param-object shape NOT touched.
   - `src/app/timer_card.rs` — 99 lines; `TimerCard` param-object shape NOT touched.
   - `src/app/debounce.rs` — 139 lines; `is_none_or` (lines 50, 61),
     `(self.now_fn)()` (lines 55, 65, 69) — NOT touched (carry-forward 3).
   - `src/domain/elapsed.rs` — `reference_end` (lines 20–26): `Paused` →
     `last_event_at` (frozen at last event); `Stopped` → `stopped_at`. Paused
     frozen rendering ALREADY works; verified, no change expected (T4-D4).
4. egui API (pinned 0.31.1, do NOT upgrade): `ctx.request_repaint_after(Duration)`
   on `egui::Context` — the exact call fixed by global decision D5 and spec §5.

## 2. Fixed Decisions for Task 4 (T4-D1 … T4-D6 — no implementer judgment)

- **T4-D1 — Predicate source**: new getter on `AppState`:
  ```rust
  pub(crate) fn has_running_timers(&self) -> bool {
      !self.running_timers.is_empty()
  }
  ```
  - Computed from the **in-memory** `running_timers` list ONLY — never a DB
    query (carry-forward 2; DB access stays at boot + inside `AppState` ops).
  - `pub(crate)` per the prefer-private rule: it is used only inside the `app`
    module (by `tempus_deck_app.rs`); tighter than the existing `pub` list
    getters, which stay unchanged. egui-free (V17) and unit-testable.
  - Single-section boolean: the condition in `update()` is one named-method call
    (single-section-boolean rule satisfied by the getter itself).
- **T4-D2 — Exact `update()` arrangement** (order conflicts resolved here; the
  repaint call is independent of render order, and this is the one arrangement):
  1. `let mut actions = Vec::new();`
  2. `let now = now_unix();` — unchanged single display read per frame (T3-D12);
     the repaint decision does NOT need `now` (it reads only the list), so the
     single-read rule is preserved untouched.
  3. `egui::CentralPanel::default().show(...)` → `TabView::show` (render).
  4. `self.drain_actions(actions);` — T3-D3 drain order preserved.
  5. AFTER the drain, evaluate the predicate on the **post-drain** state:
     ```rust
     if self.app_state.has_running_timers() {
         ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
     }
     ```
     Rationale (encoded, do not move): post-drain evaluation means (a) a timer
     stopped by this frame's drain does not schedule a pointless repaint, and
     (b) a timer just created via a drained `CreateTimer` is seen immediately,
     so ticking starts on the next frame (≤ 250 ms later). egui semantics: each
     call schedules the NEXT repaint at the earliest deadline; calling it once
     per frame while running timers exist is the intended pattern.
- **T4-D3 — Cadence constant**: `const TICK_INTERVAL_MS: u64 = 250;` — PRIVATE
  (prefer-private rule), declared in `tempus_deck_app.rs` directly after the
  import block, with a one-line doc comment referencing global decision D5.
  Used only via `Duration::from_millis(TICK_INTERVAL_MS)`; no magic number
  inline anywhere. Requires adding `use std::time::Duration;` to the imports of
  `tempus_deck_app.rs` (std group, first in the sorted import list).
  NOT placed in `clock.rs` — the constant is a UI repaint cadence, not a clock
  concept, and `clock.rs` stays untouched.
- **T4-D4 — Paused frozen value**: NO code change. Verified in
  `src/domain/elapsed.rs`: `reference_end` maps `Paused` → `last_event_at`
  (frozen at the last event) and `Stopped` → `stopped_at`, so `elapsed_seconds`
  ignores `now` for paused/stopped timers; the card renders that frozen value
  (spec §5). The only requirement on the UI side is already met: paused/stopped
  timers contribute nothing to `has_running_timers()`, so they never demand a
  repaint (V16).
- **T4-D5 — Tests**: new file `src/app/app_state_ticking_tests.rs`, wired with
  the codebase precedent at the bottom of `app_state.rs`:
  ```rust
  #[cfg(test)]
  #[path = "app_state_ticking_tests.rs"]
  mod ticking_tests;
  ```
  Standalone file with its own copies of the three tiny helpers
  (`start_request`, `in_memory_repository`, `sources`) — SANCTIONED
  duplication because `app_state_tests.rs` is at 188/200 lines and cannot
  absorb more tests. Four egui-free in-memory-SQLite tests (exact names in
  step 3.2). NO egui-dependent tests (D11/V17).
- **T4-D6 — Preservation (carry-forward 3)**: no re-introduction of
  `#[allow(dead_code)]`; `is_none_or`, `(self.now_fn)()`, the `TimerAction`
  `Hash` derive, and the `TimerCard`/`TabView` param-object shapes stay
  exactly as-is. Files NOT touched by this task: `tabs.rs`, `timer_card.rs`,
  `debounce.rs`, `clock.rs`, `mod.rs`, all of `domain/`, `persistence/`,
  `time/`, `Cargo.toml`, `Cargo.lock`.

## 3. Step-by-step Implementation

### Step 0 — Preconditions

Run in order; STOP on any mismatch:
1. `git rev-parse --abbrev-ref HEAD` → must be `feat/wave2-egui-app-shell-tabs`.
2. `git status --porcelain` → must be empty (or only gitignored `logs/` noise).
3. Read `.gitignore` and confirm `logs/` is ignored (gitignore-compliance rule).
No commit in this step.

### Step 1 — `AppState::has_running_timers` + test-module wiring

`src/app/app_state.rs` (100 → ~107 lines):
- Insert the getter AFTER the `database_path()` accessor (keeps the read-only
  accessors grouped) and BEFORE the `create_timer` doc comment:
  ```rust
  /// `true` while at least one loaded timer is in `Running` state; drives the
  /// shell's repaint-on-tick decision (T4-D1: in-memory read, never a DB query).
  pub(crate) fn has_running_timers(&self) -> bool {
      !self.running_timers.is_empty()
  }
  ```
- At the file bottom, after the existing test-module declaration, add:
  ```rust
  #[cfg(test)]
  #[path = "app_state_ticking_tests.rs"]
  mod ticking_tests;
  ```
No other change to `app_state.rs`.

### Step 2 — New test file `src/app/app_state_ticking_tests.rs` (~100 lines)

Header + helpers (mirror `app_state_tests.rs`; the helpers are needed because
this is a separate `#[path]` module — see T4-D5):

```rust
//! Repaint-predicate tests for `AppState::has_running_timers` (separate file:
//! `app_state_tests.rs` is at its 200-line limit; compiled via `#[path]`).

use rusqlite::Connection;

use super::*;
use crate::domain::TimerAction;
use crate::persistence::TimerTransition;

fn start_request() -> TimerStartRequest {
    TimerStartRequest {
        name: None,
        comment: None,
        timezone: "Europe/Lisbon".to_string(),
        hourly_rate: None,
        initial_offset: InitialOffset::zero(),
    }
}

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}
```

(`use super::*;` reaches the parent's `Timer`, `TimerStartRequest`,
`InitialOffset`, `UnixSeconds`, `TimerState`, `TimerRepository`,
`AppStateSources` the same way it does in `app_state_tests.rs`.)

Four tests, exact names and assertions:

1. `empty_state_reports_no_running_timers`
   ```rust
   let state = AppState::new(sources(in_memory_repository())).unwrap();
   assert!(!state.has_running_timers());
   ```
2. `created_timer_is_reported_running`
   ```rust
   let mut state = AppState::new(sources(in_memory_repository())).unwrap();
   state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap();
   assert!(state.has_running_timers());
   ```
3. `paused_timers_are_not_reported_running` — create, then `apply` a `Pause`
   transition 100 s later (`TimerTransition { timer_id, action:
   TimerAction::Pause, at: UnixSeconds::new(1_700_000_100) }` with `timer_id`
   taken from `state.running_timers()[0].id()` BEFORE the pause); assert
   `state.paused_timers().len() == 1` and `!state.has_running_timers()`
   (directly supports V16: paused-only state must not demand repaints).
4. `stopped_timers_are_not_reported_running` — create TWO timers (creation
   moments `1_700_000_000` and `1_700_000_010`), stop BOTH via `apply` with
   `TimerAction::Stop` at +100 s each; assert
   `state.stopped_timers().len() == 2` and `!state.has_running_timers()`.

Method-count note: each test body ≤ 2 nesting levels; `apply` calls fit in
one line each. No egui import anywhere in the file (V17).

### Step 3 — Repaint cadence in `tempus_deck_app.rs`

`src/app/tempus_deck_app.rs` (82 → ~94 lines):
- Imports: add `use std::time::Duration;` as the FIRST import (rustfmt's std
  group ordering), before `use eframe::egui;`.
- Directly after the import block, add the private constant:
  ```rust
  /// Repaint cadence while any timer runs: ~4 Hz ticking (global decision D5).
  const TICK_INTERVAL_MS: u64 = 250;
  ```
- Update the module doc header (first `//!` block) to mention the tick
  scheduling: e.g. change the second sentence to "...drains deferred user
  actions, and schedules the repaint-on-tick cadence while any running timer
  exists (D5)." Keep it to 3 lines total; no comment-heavy style.
- `update` becomes EXACTLY (only the trailing `if` block is new; everything
  above it stays byte-identical to current HEAD):
  ```rust
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
      let mut actions = Vec::new();
      let now = now_unix();
      egui::CentralPanel::default().show(ctx, |ui| {
          let Self {
              app_state,
              debounce,
              selected_tab,
          } = self;
          let mut tab_view = TabView {
              app_state: &*app_state,
              selected: selected_tab,
              now,
              debounce,
              actions: &mut actions,
          };
          tab_view.show(ui);
      });
      self.drain_actions(actions);
      if self.app_state.has_running_timers() {
          ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
      }
  }
  ```
- Do NOT touch `new` or `drain_actions`.

### Step 4 — Gate

Via `alpine-vm` MCP only (step 7 procedure below). Acceptance: exit code 0 AND
`ALL CHECKS PASSED` (fmt-check, `cargo check --locked`, `cargo test --locked`,
clippy `-D warnings` — all four PASS).

### Step 5 — Windows cross-build check

Same command as Task 3 (the app/ code is what ships on Windows):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm \
  -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  rust cargo build --locked --target x86_64-pc-windows-gnu
```

Exit code 0 required (authoritative). On failure: report and STOP — do not
remove `--locked` or change dependencies.

### Step 6 — Verification

1. **Line/structure audit**: every touched `src/` file ≤ 200 lines —
   expected: `app_state.rs` ≈ 107, `app_state_ticking_tests.rs` ≈ 100,
   `tempus_deck_app.rs` ≈ 94. If any exceeds 200, STOP and report (no
   sanctioned split is pre-approved for this task; sizes above leave ample
   headroom).
2. **Spec checklist recheck for 4.5a** (Task 4 owns V15/V16):
   - V15 (Live tick): the readout of a running timer advances while the app is
     idle, driven by exactly one `request_repaint_after(250 ms)` call site in
     `update`, gated by `has_running_timers()`.
   - V16 (Paused frozen): paused readout does not change while idle
     (`elapsed.rs` `reference_end` — verified, unchanged); no repaint requested
     when only paused/stopped/empty state exists (tests 1, 3, 4 of step 3.2).
   - V17 (egui-free logic): `app_state.rs` and the new test file import no egui
     items; `tempus_deck_app.rs` gains no domain/persistence logic.
   - V18 (Gate): green, cited with the log filename.
3. **Carry-forward audit (4.5b input)**:
   - `grep -n request_repaint src/` (host) or `sh -c "grep -rn request_repaint
     /multi-time-counter/src"` (VM) → exactly ONE hit, in
     `tempus_deck_app.rs::update`. No hit in `tabs.rs`/`timer_card.rs`.
   - The 250 ms value appears ONLY via `TICK_INTERVAL_MS` (no literal `250` in
     a `from_millis` call anywhere else).
   - Single `now_unix()` display read per frame preserved in `update`; drain
     order (render → drain) unchanged; per-action `now_unix()` at drain time
     unchanged.
   - No DB read added to the frame path: the predicate touches only
     `running_timers` (in-memory); no new `list_by_state` call outside
     `reload_from_db`.
   - `grep -rn "allow(dead_code)" src/` → zero hits.
   - `debounce.rs` untouched: `is_none_or` and `(self.now_fn)()` still present
     (`git diff --stat` must show no `debounce.rs` entry).
   - `TimerAction` `Hash` derive still in `src/domain/timer_state.rs`
     (`git diff --stat` shows no `domain/` entry).
4. **Gitignore compliance before the commit**: `git status --porcelain`;
   verify no `logs/` path is staged (`logs/checks/` stays untracked); stage
   only the three files listed in step 8.

### Step 7 — Gate procedure (every gate run)

Via `alpine-vm` MCP only:
1. `alpine-vm_vm_status` (always first).
2. `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Acceptance: exit code 0 AND `ALL CHECKS PASSED` in output. On failure, read
   the newest `logs/checks/dev-checks-<UTC>.log` via
   `alpine-vm_vm_run_command` (`ls` then `cat`), fix only the in-scope files of
   this plan, and re-run. Maximum 3 attempts; then stop and return to the caller.
4. If the MCP tools are unavailable, write the code and return
   "gate run requested" to the caller; do not commit ungated `src/` changes.

### Step 8 — Commit (only this one, gated)

| Commit | Message | Contents |
|---|---|---|
| C1 | `feat(app): tick running timers with scheduled repaints` | `src/app/app_state.rs` (getter + test-mod decl), `src/app/app_state_ticking_tests.rs` (new), `src/app/tempus_deck_app.rs` (constant, import, update tail) |

Rules: no pushes, no branch changes, no TODO-file edits, no version changes, no
doc-file edits (`.agent/project-structure.md`, `architecture.md`, `docs/` are
Task 5 / 4.4 scope). `git status --porcelain` clean after the commit (except
gitignored `logs/`).

### Step 9 — Manual validation note for the user (required deliverable)

Append verbatim to the Task 4 completion summary returned to the caller:

> **Windows manual validation (user action required):** run the app on Windows.
> 1) Click "New timer" and leave the window idle — the running card's
> HH:MM:SS readout must now advance by itself about every second (no mouse
> input needed; repaint cadence 250 ms). 2) Pause it — the paused card's
> readout freezes at the pause value and does NOT advance while the window
> stays idle. 3) Resume — ticking restarts. 4) Stop every timer (Running list
> empty, or only paused/stopped cards remain) — the app must go fully idle:
> with the window untouched, the readouts must not change and there must be no
> repaint churn (check e.g. no per-second CPU/GPU wake from the app; the
> UI only redraws on interaction in that state). 5) Note: after this task's
> repaint cadence, a just-clicked button re-enables by itself ~300 ms later
> (visible within ~2 tick frames) — but ONLY while at least one timer is
> Running; in a paused-only/empty state the debounce re-enable still becomes
> visible on the next user interaction (no repaint demand exists there).

## 4. Out of Scope (explicit — do NOT touch)

- Settings tab content (Wave 5); layout switching (Wave 5); info window,
  name/comment editing (Wave 3); backdating input (Wave 3); rate UI (later wave).
- Any change to `elapsed_seconds` / `domain/` (paused-freeze logic verified,
  already correct), `persistence/`, `time/`, `clock.rs`, `debounce.rs`,
  `tabs.rs`, `timer_card.rs`, `mod.rs`.
- Docs updates (`.agent/project-structure.md`, `architecture.md`,
  `docs/egui-ui-conventions.md` — Task 5 / 4.4); TODO `[DONE]` marking (4.6);
  merge/push (step 5); version bump (D10).
- No new dependencies; no dep upgrades; no `Cargo.lock` changes.

## 5. Risks & Fallbacks

- **egui API**: `Context::request_repaint_after(std::time::Duration)` is the
  exact call fixed by global decision D5 on the pinned egui 0.31.1. If it
  fails to compile on the pinned version, STOP and report the compiler error —
  do not substitute `request_repaint()` or a different mechanism.
- **Clippy `-D warnings`**: `has_running_timers` is used by
  `tempus_deck_app.rs`, so no dead-code warning is expected; the test module is
  `#[cfg(test)]`-gated like the existing ones. Fix lint findings inside the
  planned structure only.
- **File-size**: projections in step 6.1 leave ≥ 90 lines of headroom; no split
  is anticipated.
- **VM/Docker unavailable** ⇒ gate cannot run ⇒ pause and notify the user
  (no host fallback; host has no Cargo).
