# Task 1 Front-end Verification — Wave 2 Main Window Shell (4.5a)

> **Scope:** Task 1 window shell only: native title, resizability, single-window structure,
> Task 1 module skeleton, data-dir/SQLite/timezone boot wiring, state/UI boundaries,
> and the shell-owned verification checks. Tab contents, cards, interactions, and ticking
> are deferred to Tasks 2–4 and are not failures here.
>
> **Baseline:** `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` §1 and §7.
> **Task-specific interpretation:** `.kilo/plans/20261209-wave2-task1-main-window-shell.md`
> §1 and §3.1 require six `src/app/` files now; the eight-file state is wave-final.
> **Reviewed HEAD:** `494a82d` on `feat/wave2-egui-app-shell-tabs` (Task 1 commits
> `cb33794`, `6bae8d3`, `726daa5`, `494a82d`).
> **Gate evidence:** caller-supplied last container run after `726daa5`: exit 0,
> `ALL CHECKS PASSED` (`fmt-check`, `check`, `test`, `clippy`). No gate rerun was performed.

## Overall Verdict

**PASS for Task 1 shell scope.** Every Task 1-owned requirement is implemented.
There are no FAIL verdicts and no blocking front-end quality defects. Partial checklist
verdicts are caused only by wave-final requirements assigned to Tasks 2–4.

| §7 checklist status | Count |
|---|---:|
| MET | 4 |
| PARTIAL | 3 |
| NOT-VERIFIABLE (later task) | 12 |
| FAIL | 0 |
| **Total** | **19** |

## 1. Window Shell Spec Diff (§1)

| Spec item | Verdict | Implementation evidence / diff |
|---|---|---|
| §1.1 app identifier and native title are exactly `TempusDeck` | MET | `src/main.rs:8` defines `APP_NAME`; `src/main.rs:12-14` applies it with `ViewportBuilder::with_title`; `src/main.rs:18-20` passes the same value to `eframe::run_native`. Using the constant preserves the required literal value and removes duplication. |
| §1.1 resizable is explicitly enabled | MET | `src/main.rs:14` calls `.with_resizable(true)`. |
| §1.1 Wave 0 inner size is allowed; no min/max constraints required | MET | `src/main.rs:15` sets `[600.0, 400.0]`; `src/main.rs:11-17` adds no minimum or maximum constraints. The implemented default size matches the spec. |
| §1.1 single native window | MET (static) | The only native boot is `src/main.rs:18-22`; the UI uses one `egui::CentralPanel` at `src/app/tempus_deck_app.rs:38-45`. No additional native run, viewport, or `egui::Window` creation exists in `src/`. Runtime confirmation remains an operator smoke test. |
| §1.1 Wave 0 placeholder and inline app are removed | MET | `src/main.rs:1-23` is now only bootstrap code and imports `tempusdeck::app::TempusDeckApp` at line 6. No Wave 0 placeholder string or inline `TempusDeckApp` implementation remains in `src/main.rs`; the app implementation is in `src/app/tempus_deck_app.rs:12-47`. |
| §1.2 Task 1 `app/` module skeleton and re-exports | MET | Exactly the six Task 1 files exist: `mod.rs`, `tempus_deck_app.rs`, `app_state.rs`, `tabs.rs`, `clock.rs`, and `data_dir.rs`. `src/app/mod.rs:7-15` declares them and exports the required app/state/clock API. `timer_card.rs` and `debounce.rs` are intentionally absent until Task 3. |
| §1.2 library declares the app module | MET | `src/lib.rs:3` declares `pub mod app;` beside the existing modules. |
| §1.2 thin main and `TempusDeckApp::new(cc)` boot sequence | MET | `src/main.rs:18-22` constructs the app through the creator closure. `src/app/tempus_deck_app.rs:18-33` resolves the data directory, builds the DB path, opens SQLite, constructs `TimerRepository`, reads the timezone, and builds `AppState`. |
| §1.2 schema preparation through `TimerRepository::new` | MET | `src/app/tempus_deck_app.rs:23` calls `TimerRepository::new`; `src/persistence/timer_repository.rs:25-27` invokes `prepare_connection`; `src/persistence/schema.rs:104-106` enables foreign keys and applies the schema. No duplicate boot-time `apply_schema` call exists. |
| §1.2 data-dir path, pure resolver, and directory creation | MET | `src/app/data_dir.rs:7-9` fixes the filename/app directory/environment names; lines 14-19 map injected `APPDATA` to `<base>/TempusDeck`; lines 22-25 read the environment and call `create_dir_all`. `src/app/tempus_deck_app.rs:19-23` joins `tempusdeck.sqlite3` before opening the connection. Resolver tests are at `src/app/data_dir.rs:28-50`. See non-blocking issue Q2 for the missing-Windows-`APPDATA` edge. |
| §1.2 timezone dependency, one boot read, and storage in `AppState` | MET for Task 1 | `Cargo.toml:10` declares `iana-time-zone = "0.1"`; `Cargo.lock:1408-1420` locks `iana-time-zone` 0.1.65 and `Cargo.lock:2919` links it to `tempusdeck`. `src/app/tempus_deck_app.rs:24-29` reads once and injects the value; `src/app/app_state.rs:13,31,60-62` stores/exposes it. Passing it to each new timer is Task 3 and is not yet verifiable. |
| §1.2 sole system-clock call site | MET | `src/app/clock.rs:7-15` contains the only `SystemTime::now()` call found in `src/`; pure mapping tests are at lines 18-43. Consumers arrive with Tasks 3–4. |
| §1.3 `AppState` is egui-free and tested with in-memory SQLite | MET | `src/app/app_state.rs:3-9` imports only std, timezone error, domain, and persistence items. Its inline test module starts at line 108 and uses `Connection::open_in_memory()` at lines 128-130. |
| §1.3 egui files are thin renderers/delegators | MET for current shell | `src/app/tempus_deck_app.rs:37-46` only creates the central panel and delegates to `TabView`; `src/app/tabs.rs:23-49` dispatches and renders the planned stubs. SQLite connection setup is confined to the prescribed boot constructor at `src/app/tempus_deck_app.rs:18-29`, not the render path. |
| §1.3 source files stay within 200 lines | MET for all Task 1 files | Line counts: `app_state.rs` 184, `tabs.rs` 50, `data_dir.rs` 50, `tempus_deck_app.rs` 47, `clock.rs` 43, `main.rs` 23, `mod.rs` 15, `lib.rs` 6. |
| §1.2 wave-final `timer_card.rs` and `debounce.rs` | NOT-VERIFIABLE (Task 3) | Both are explicitly excluded from Task 1 by the task plan §1.2/§3.1. Their absence is correct at this checkpoint. |

## 2. Verification Checklist Diff (§7 V1–V19)

| ID | Verdict | Evidence / reason |
|---|---|---|
| V1 Window | MET | Title/app ID, explicit resizability, default size, and single native bootstrap: `src/main.rs:8-22`. Placeholder removal and modular app: `src/main.rs:6`, `src/app/tempus_deck_app.rs:12-47`. Static-source verification only; no Windows GUI was launched. |
| V2 Modules | PARTIAL | The six files required for Task 1 exist and all Task 1 source files are ≤200 lines. The exact eight-file wave-final set still lacks Task 3's `timer_card.rs` and `debounce.rs`, as explicitly allowed by task plan §3.1. |
| V3 Data dir | MET | Pure injected resolver: `src/app/data_dir.rs:14-19`; creation wrapper: lines 22-25; DB filename and boot join/open: line 7 and `src/app/tempus_deck_app.rs:19-23`. Q2 records a non-blocking Windows edge-policy clarification. |
| V4 Timezone | PARTIAL | Dependency/lockfile, single boot read, and `AppState` storage are MET (`Cargo.toml:10`; `src/app/tempus_deck_app.rs:24-29`; `src/app/app_state.rs:13,31`). Propagation into every `TimerStartRequest` belongs to Task 3. |
| V5 Tabs | NOT-VERIFIABLE (Task 2) | Shell foundations exist: three variants at `src/app/tabs.rs:11-15` and default `Tab::Running` at `src/app/tempus_deck_app.rs:30-33`. The top-level selector is intentionally Task 2. |
| V6 Running tab | NOT-VERIFIABLE (Task 2) | `src/app/tabs.rs:32-37` is the approved heading/count stub, not the final merged running/paused card list. |
| V7 History tab | NOT-VERIFIABLE (Task 2) | `src/app/tabs.rs:39-45` is the approved heading/count stub; stopped cards and read-only content arrive in Task 2. |
| V8 Settings tab | NOT-VERIFIABLE (Task 2) | A heading stub exists at `src/app/tabs.rs:47-49`, but the selectable final tab cannot be acceptance-tested until Task 2. |
| V9 New timer | NOT-VERIFIABLE (Task 3) | Creation UI and `AppState::create_timer` are explicitly outside Task 1. |
| V10 Default name | NOT-VERIFIABLE (Task 3) | No timer card/creation flow exists yet; this is not a shell defect. |
| V11 Card content | NOT-VERIFIABLE (Task 3) | `timer_card.rs` is intentionally absent until Task 3. |
| V12 Buttons per state | NOT-VERIFIABLE (Task 3) | No action buttons are implemented in the shell; Task 3 owns them. |
| V13 Debounce | NOT-VERIFIABLE (Task 3) | `debounce.rs` is intentionally absent until Task 3. |
| V14 No direct DB writes | MET for implemented shell; recheck in Task 3 | The render path (`src/app/tempus_deck_app.rs:37-46`, `src/app/tabs.rs:23-49`) has no `Connection` or SQL. The only production connection open is prescribed boot wiring at `src/app/tempus_deck_app.rs:21-23`; `AppState` privately owns the repository at `src/app/app_state.rs:11-18`. Future mutation paths still require Task 3 verification. |
| V15 Live tick | NOT-VERIFIABLE (Task 4) | No running readout or repaint cadence is required in Task 1. |
| V16 Paused frozen | NOT-VERIFIABLE (Task 4) | No live/paused readout or idle-repaint behavior is required in Task 1. |
| V17 egui-free logic | PARTIAL | `app_state.rs` is egui-free with in-memory SQLite tests (`src/app/app_state.rs:3-9,108-184`), and current renderers only delegate/render. The `debounce.rs` half of this checklist item belongs to Task 3. |
| V18 Gate | MET | Caller-supplied result after `726daa5`: `ALL CHECKS PASSED`, exit 0, covering `fmt-check`, `check`, `test`, and `clippy`. HEAD adds only `494a82d` module documentation after that run; this verification did not rerun Cargo. |
| V19 Styling | NOT-VERIFIABLE (Task 3) | Current shell uses default egui construction and contains no theme/font/color overrides (`src/main.rs:11-17`; `src/app/tempus_deck_app.rs:38-45`). Card separation cannot be checked until Task 3 cards exist. |

## 3. Front-end Quality Issues and Fix Steps

### Q1 — Low, forward-looking maintainability risk: `app_state.rs` is near the file-size cap

- **Evidence:** `src/app/app_state.rs` is 184 lines. Task 3 is planned to add `create_timer`
  and `apply`; adding them without first extracting code risks exceeding the 200-line rule.
- **Current impact:** none; the file is compliant and this is not a Task 1 failure.
- **Fix steps for the Task 3 plan, before adding those methods:**
  1. Create `src/app/boot_error.rs` and move `BootError` plus its `Display`, `Error`, and
     `From` implementations from `app_state.rs:69-106` into it.
  2. Update `src/app/mod.rs` declarations/re-exports and the two existing imports so the
     public `BootError` path remains unchanged.
  3. Add Task 3 creation/transition logic only after the extraction, then run the full
     container gate.
- **Authority:** this follows the already-recorded contingency in Task 1 plan §2a and
  `.kilo/plans/20261209-wave2-task1-simplification.md` §4; it requires no new architecture decision.

### Q2 — Low, policy clarification: missing/blank Windows `APPDATA` uses the process current directory

- **Evidence:** `src/app/data_dir.rs:14-19` falls back to `.` for `None` or blank input on
  every OS, and lines 46-49 explicitly test the blank fallback. The front-end spec §1.2
  describes current-directory fallback for non-Windows container tests, while the Task 1
  implementation plan explicitly broadens it to any missing/blank value.
- **Current impact:** no normal-path defect and no Task 1 FAIL because the implementation
  matches its approved task plan. On a Windows host with missing/blank `APPDATA`, however,
  the DB location would depend on the launch working directory rather than a stable per-user
  directory.
- **Fix steps if the planner chooses the stricter spec interpretation:**
  1. Record the Windows missing/blank-`APPDATA` policy explicitly in the next relevant plan;
     do not leave the choice to a junior implementer.
  2. Return a dedicated boot error on Windows for missing/blank `APPDATA` (or specify another
     stable per-user fallback), while retaining `.` only for non-Windows test/container use.
  3. Add platform-specific resolver/boot tests and rerun the container gate.
  4. If current-directory fallback is instead intentional on Windows, amend the front-end spec
     wording and accept the launch-directory dependency explicitly.

## 4. Responsive, Accessibility, Styling, and Performance Review

- **Responsive:** MET for Task 1. The window is resizable (`src/main.rs:14`) and content is
  hosted in a central panel without fixed-position layout (`src/app/tempus_deck_app.rs:39-45`).
  Adaptive vertical/horizontal timer layout remains Wave 5.
- **Accessibility:** MET for the current shell. There are no icon-only or custom controls;
  current text uses standard egui headings/labels (`src/app/tabs.rs:32-49`). Final keyboard
  and control-label checks belong with Task 2/3 interactive widgets.
- **Styling:** MET for the current shell. No custom theme, fonts, colors, or style overrides
  were found. The 600×400 initial size matches §1.1 and is not a UX deviation.
- **Performance/state loading:** MET for Task 1. `AppState::new` loads each timer state once
  at boot (`src/app/app_state.rs:28-45`); `update` only reads in-memory slices through the tab
  stub and performs no per-frame DB query (`src/app/tempus_deck_app.rs:38-45`). Repaint-on-tick
  is intentionally deferred to Task 4.

## 5. Implementer Restriction / Scope Check

The implementation stayed within Task 1's structural authority:

- It added the six prescribed shell modules and did not prematurely add the Task 3 card or
  debounce modules.
- It did not add the Task 2 selector/final tab contents, Task 3 creation/actions, or Task 4
  repaint behavior; `src/app/tabs.rs` contains only the approved dispatch stubs.
- Boot persistence is in the exact constructor location allowed by the plan, not in rendering.
- The simplification commit only introduced `APP_NAME` and simplified the creator closure;
  it did not alter the specified title, identifier, size, or resizability.
- No front-end structural deviation requiring implementer escalation was found.

## 6. Verification Limitation and Required Later Rechecks

No Windows executable was launched and no Cargo command was rerun, per this step's instructions.
Title, resizability, single-window behavior, and visual defaults are therefore source-verified,
not operator-observed. When a Windows executable is available, the operator should launch it,
confirm one window titled `TempusDeck`, resize it, and close it. Tasks 2, 3, and 4 must re-run
their respective 4.5a checks for all NOT-VERIFIABLE rows and recheck V14/V17/V19 after adding
interactive mutation, debounce, cards, and ticking.

**Final Task 1 shell verdict: PASS; 0 failures, 0 blocking issues, 2 non-blocking quality observations.**
