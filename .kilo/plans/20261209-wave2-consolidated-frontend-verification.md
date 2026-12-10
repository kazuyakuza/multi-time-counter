# Wave 2 Consolidated Front-end Verification Report (4.5a — Tasks 1–4)

Contents: [Header](#1-report-header) · [Final V1–V19 verdicts](#2-final-v1v19-verdicts) · [Per-task summary](#3-per-task-report-summary) · [Issues register](#4-issues-register) · [Deferred / out of scope](#5-out-of-scope--deferred) · [Operator checklist](#6-operator-manual-validation-checklist) · [Disposition](#7-final-disposition)

## 1. Report header

- **Baseline:** `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (4.1a); covers Wave 2 UI Tasks 1–4 — V1–V17 + V19 for the whole wave, V18 = gate evidence.
- **Method:** consolidated from the four per-task static-source 4.5a reports. No Windows GUI was launched anywhere in the wave: every runtime behavior is source/unit-verified, and visual/runtime confirmation is an explicit operator checklist (§6).
- **Reviewed HEAD:** `f46cdf1` on `feat/wave2-egui-app-shell-tabs`.
- **Gate evidence:** green container gate at HEAD `f46cdf1` — exit 0, `ALL CHECKS PASSED` (fmt-check, check, test, clippy), 144 tests passed / 0 failed, log `logs/checks/dev-checks-20261210T145123Z.log` (caller-supplied HEAD rerun, verified against the log in the task's precondition check).
- **Source reports:** `.kilo/plans/20261209-wave2-task1-frontend-verification.md`, `20261209-wave2-task2-frontend-verification.md`, `20261209-wave2-task3-frontend-verification.md`, `20261209-wave2-task4-frontend-verification.md` (all under `.kilo/plans/`).

## 2. Final V1–V19 verdicts

File:line references were re-checked against the source at the reviewed HEAD before being written here. Verdict vocabulary is limited to `MET`, `MET (structure) + operator-pending`, `MET (static)`, `MET (source/unit)`.

| ID | Item | Final verdict | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V1 | Window | MET | `src/main.rs:8-22` — `APP_NAME` (8), `with_title` (13), `with_resizable(true)` (14), single `eframe::run_native` (18-22); Wave 0 placeholder removed | Operator: one window titled TempusDeck, resizable, closes cleanly |
| V2 | Modules | MET | Final `src/app/` set is 11 files — the spec's 8 plus sanctioned additions `boot_error.rs` (Task 1 Q1 extraction) and `app_state_tests.rs` / `app_state_ticking_tests.rs` (`#[path]` test splits, T3-D14/T4-D5); `src/lib.rs:3` declares `pub mod app`. Real line counts: `app_state.rs` 110, `app_state_tests.rs` 188, `app_state_ticking_tests.rs` 74, `boot_error.rs` 46, `clock.rs` 43, `data_dir.rs` 50, `debounce.rs` 139, `mod.rs` 20, `tabs.rs` 127, `tempus_deck_app.rs` 93, `timer_card.rs` 99; `main.rs` 23 — all ≤ 200 | — |
| V3 | Data dir | MET | `src/app/data_dir.rs:7,14-19,22-25` — pure injected resolver, `DATABASE_FILE_NAME`, `create_dir_all`; boot join/open at `src/app/tempus_deck_app.rs:28-31` | Operator: `%APPDATA%\TempusDeck\tempusdeck.sqlite3` created on first run |
| V4 | Timezone | MET | `iana-time-zone = "0.1"` at `Cargo.toml:10`; single boot read `src/app/tempus_deck_app.rs:33`; stored in `AppState` (`src/app/app_state.rs:15,33,62-64`); propagated to every `TimerStartRequest` (`src/app/app_state.rs:84`) | — |
| V5 | Tabs | MET (static) | `src/app/tabs.rs:15-30,60-68` — three variants, single-sourced `Tab::label()`, selector row; default `Tab::Running` (`src/app/tempus_deck_app.rs:42`) | Operator: selector works with mouse/keyboard |
| V6 | Running tab | MET | `src/app/tabs.rs:70-110` — running cards before paused (92-93), ascending id from repository `ORDER BY id`, `TimerCard` per timer (96-105), empty state `No active timers.` (89) | Operator: mixed running/paused cards appear in order |
| V7 | History tab | MET | `src/app/tabs.rs:112-121`; `src/app/timer_card.rs:52-66` (`Stopped: <ISO>` at 60); zero buttons for Stopped (`timer_card.rs:78`) | Operator: stopped cards render name/stop ISO/final elapsed, no buttons |
| V8 | Settings tab | MET | `src/app/tabs.rs:123-126` — heading + placeholder label only | — |
| V9 | New timer | MET | `src/app/tabs.rs:78-85` (Running-only button); `src/app/app_state.rs:80-92` — `Timer::start` with name/comment/rate/offset all unset (82-86), `save` (89), `reload_from_db` (90); tests `src/app/app_state_tests.rs:80-106` | Operator: one click → one new Running card |
| V10 | Default name | MET | Unnamed creation (`src/app/app_state.rs:82`) ⇒ `display_name()` renders the ISO start date/time (`src/app/timer_card.rs:37-39`) | Operator: new card name equals its Started ISO value |
| V11 | Card content | MET | `src/app/timer_card.rs:37-65` — name (37-39), full `HH:MM:SS` via `SegmentVisibility::all_visible()` (47), `--:--:--` error fallback (16,48), `Started: <ISO>` for Running/Paused (62-64) | Operator: readout/label present on every active card |
| V12 | Buttons per state | MET | `src/app/timer_card.rs:68-80` — Running → Pause+Stop (70-73), Paused → Resume+Stop (74-77), Stopped → none (78); full-word labels (93-99) | Operator: button sets match the state table |
| V13 | Debounce | MET (source/unit) | `src/app/debounce.rs:11,47-70` — `BUTTON_DEBOUNCE_MS = 300`, per-`(id, action)` keys, independent creation gate, injected test clock; inline tests 73-139; usage `src/app/timer_card.rs:82-90` and `src/app/tabs.rs:78-85` | Operator: clicked button shows disabled feedback; second activation within 300 ms does nothing; re-enables ~300 ms later while a timer runs |
| V14 | No direct DB writes | MET | No `Connection`/SQL in `tabs.rs`/`timer_card.rs`; boot-only open in `src/app/tempus_deck_app.rs:30-32`; all writes via `AppState` → `TimerRepository` (`src/app/app_state.rs:89,98`) | — |
| V15 | Live tick | MET (structure) + operator-pending | One `request_repaint_after` call site (`src/app/tempus_deck_app.rs:90`), post-drain (85), gated by `has_running_timers()` (89-91); `TICK_INTERVAL_MS = 250` at line 18; per-frame `now_unix()` display read (69) | Operator item 1 of §6 |
| V16 | Paused frozen | MET (structure) + operator-pending | `src/domain/elapsed.rs:19-33` freezes Paused at last event; predicate excludes paused/stopped/empty (`src/app/app_state.rs:72-74`; tests `src/app/app_state_ticking_tests.rs:22-74`) | Operator items 2–3 of §6 |
| V17 | egui-free logic | MET | `src/app/app_state.rs:6-11` imports no egui (in-memory SQLite tests via `#[path]` at 104-110); `debounce.rs` egui-free with inline tests (73-139); egui files contain rendering/delegation only | — |
| V18 | Gate | MET | `ALL CHECKS PASSED`, exit 0, 144/0 tests, at HEAD `f46cdf1`, log `logs/checks/dev-checks-20261210T145123Z.log` | — |
| V19 | Styling | MET (static) | Default egui theme; cards as `Frame::group` + 8 px spacing (`src/app/timer_card.rs:15,27-35`); no theme/font/color overrides anywhere in `src/app/` | Operator: separation/labels legible under the default theme |

## 3. Per-task report summary

| Task | Source report | Outcome |
|---|---|---|
| 1 | `.kilo/plans/20261209-wave2-task1-frontend-verification.md` | PASS — 4 MET / 3 PARTIAL / 12 later-task; issues: Q1 file-split → resolved (`boot_error.rs` extraction), Q2 APPDATA policy → recorded, not fixed |
| 2 | `.kilo/plans/20261209-wave2-task2-frontend-verification.md` | PASS — selector, membership, read-only History, placeholder; issue: scroll-region observation → resolved in Task 3 |
| 3 | `.kilo/plans/20261209-wave2-task3-frontend-verification.md` | STATIC PASS — 10 MET / 2 deferred to Task 4; HEAD gate rerun later satisfied at `f46cdf1`; Q1 runtime-visibility follow-up folded into §6 |
| 4 | `.kilo/plans/20261209-wave2-task4-frontend-verification.md` | STATIC PASS — V15/V16 scheduling and frozen-value logic MET; operator list issued; Q1 stale-frame risk escalated (§4) |

## 4. Issues register

| ID | Origin | Summary | Status | Disposition |
|---|---|---|---|---|
| Q1 | Task 4 report §3 | Paused-only Stop may leave a stale card until the next interaction (no follow-up repaint when the post-drain state has no Running timers). NOT runtime-reproduced. | **OPEN — ESCALATED** | Must NOT be fixed silently. Escalate to the caller: any fix requires a planner-approved amendment (one interaction-driven `ctx.request_repaint()` after a successful drain, preserving the no-idle-repaint rule) + full gate. The §6 operator check exists to reproduce it. |
| Q2 | Task 1 report §3 | Missing/blank Windows `APPDATA` falls back to the launch directory (matches the approved Task 1 plan, diverges from spec wording). | OPEN — policy clarification deferred to a later wave/planner | Record only; no code change in Task 5. |
| Scroll region | Task 2 report §3 | Long lists lacked a scroll area. | RESOLVED | `egui::ScrollArea` around Running/History lists landed in Task 3 (`src/app/tabs.rs:73-75,114-120`). |
| Debounce runtime visibility | Task 3 report §4 Q1 | Disabled-state feedback and idle re-enable need runtime confirmation. | FOLDED into §6 operator checks | Record only. |
| Clippy `--all-targets` gap | Wave tooling observation | `scripts/dev-checks.sh:45` runs `cargo clippy --locked -- -D warnings` WITHOUT `--all-targets`, so `#[cfg(test)]` code is not linted. | OPEN — known gap, **do not fix in this task** | Recorded in the issues register AND as a "Known gaps" note in `docs/egui-ui-conventions.md` (§9). Any change to `scripts/dev-checks.sh` is out of scope. |

## 5. Out-of-scope / deferred

| Feature | Wave |
|---|---|
| Info window (second window, name/comment editing, pause/resume event list) | Wave 3 |
| Backdating input (initial time before start) | Wave 3 |
| Exit-confirm dialog, crash-checkpoint restore prompt | Wave 4 |
| Settings tab content (segment visibility, layout, exit behavior, rate defaults) | Wave 5 |
| Vertical/horizontal layout switching | Wave 5 |
| Hourly-rate UI on cards (rate display + live total) | Later wave |
| History search/filter/deletion | Future |
| README "Status & Roadmap" refresh (see §6) | Wave 6 docs pass |

README check (Task 5, check-only): both stale notes remain — `README.md:141` still calls `architecture.md` a "planning-stage draft until Wave 0/1", and `README.md:179` still says "the app implementation is not started". README.md was NOT edited: both are already recorded deferred items (Wave 1 decision and `context.md` "Known deferred items"); the roadmap refresh belongs to the Wave 6 docs pass and the wave-close context refresh (planner-owned).

## 6. Operator manual-validation checklist

1. Click "New timer" and leave the window idle — the running card's HH:MM:SS readout advances by itself about every second (250 ms repaint cadence; no mouse input).
2. Pause it — the readout freezes at the pause value and does not advance while the window stays idle. Resume — ticking restarts.
3. With only paused/stopped timers or no timers, leave the window untouched — no readout changes and no recurring repaint/CPU/GPU wake; the UI redraws only on interaction.
4. Debounce: a just-clicked button re-enables by itself ~300 ms later — but ONLY while at least one timer is Running; in a paused-only/empty state the re-enable becomes visible on the next user interaction.
5. Q1 reproduction check (escalated issue): paused-only session → click Stop once → leave idle → the card disappears and the timer appears in History WITHOUT further interaction. Repeat by pausing the last Running timer and stopping it, again leaving the window idle. If the stale card reproduces, report it to the caller — do not patch it in this task.

## 7. Final disposition

Every Wave 2 front-end behavior item (V1–V17, V19) is MET by static/source/unit evidence or pending operator visual validation; V18 is green at HEAD `f46cdf1`. No Wave 2 UI behavior remains unimplemented. Runtime Windows validation is consolidated in §6; Q1 remains open and escalated.
