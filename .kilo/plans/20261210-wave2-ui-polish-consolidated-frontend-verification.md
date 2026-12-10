# Wave 2 UI Polish Consolidated Front-end Verification Report (4.5a — Tasks 1–5)

Contents: [Report header](#1-report-header) · [Final V20–V35 verdicts](#2-final-v20v35-verdicts) · [Source line-count audit](#3-source-line-count-audit-max-lines-rule) · [Per-task summary](#4-per-task-report-summary) · [Issues register](#5-issues-register) · [Deferred / out of scope](#6-out-of-scope--deferred) · [Operator checklist](#7-operator-manual-validation-checklist) · [Disposition](#8-final-disposition)

## 1. Report header

- **Baseline:** `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`, binding revision section "Wave 2 Follow-up Revision — UI Polish & Fixes (4.1a, 2026-12-10)" (R0–R7, V20–V35); R2.1/V21 as AMENDED (private `mod style;`).
- **Method:** consolidated from the five per-task static 4.5a reports; verdicts re-verified against `src/` at HEAD `5299a57`. No GUI was launched anywhere in the wave — runtime confirmation is the operator checklist (§7).
- **Reviewed HEAD:** `5299a57` on `feat/wave2-ui-polish`.
- **Gate evidence:** caller-supplied HEAD rerun — `ALL CHECKS PASSED` (`logs/checks/dev-checks-20261210T211436Z.log:468`), exit 0, 157 tests passed / 0 failed (`:450`); the log ends with the fmt-check PASS (`:2`), check PASS (`:286`), test PASS (`:464`) and clippy PASS lines and was inspected read-only (existence and totals re-verified).
- **Docs-only task statement:** Task 6 verification is docs-only; no container gate is required (no `src/` change) and none was run.
- **Source reports:** `.kilo/plans/20261210-wave2-ui-polish-task1-frontend-verification.md`, `20261210-wave2-ui-polish-task2-frontend-verification.md`, `20261210-wave2-ui-polish-task3-frontend-verification.md`, `20261210-wave2-ui-polish-task4-frontend-verification.md`, `20261210-wave2-ui-polish-task5-frontend-verification.md` (all under `.kilo/plans/`).

## 2. Final V20–V35 verdicts

File:line references were re-checked against `src/` at the reviewed HEAD before being written here. Verdict vocabulary is limited to `MET`, `MET (static)`, `MET (source/unit)`, `MET (structure) + operator-pending`.

| ID | Item | Final verdict | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V18 | Gate | MET | `ALL CHECKS PASSED`, exit 0, 157/0 tests at HEAD, log `logs/checks/dev-checks-20261210T211436Z.log` (`157 passed; 0 failed` at line 450; `ALL CHECKS PASSED` at line 468) | — |
| V20 | Release/debug launch | MET (static) + operator-pending | `src/main.rs:1` exact D-A attribute; sole `windows_subsystem` occurrence under `src/`; objdump-cited `Subsystem 00000002 (Windows GUI)` release / `00000003 (Windows CUI)` debug (task-1 report) | Group B1 |
| V21 | App-wide style | MET (static) | Constants `src/app/style.rs:15-43`; `apply` `:48-70` via `ctx.style_mut`/`text_styles`; sole call `src/app/tempus_deck_app.rs:31` inside `with_state`; private `mod style;` at `src/app/mod.rs:14` — **amended R2.1 satisfied; the original public-exposure wording is superseded by the 2026-12-10 revision (FE-T2-01 closed by spec amendment, no code change)** | Group B2 |
| V22 | Name separation | MET (static) + operator-pending | `src/app/timer_card.rs:43-49` — `Label` with `.heading().strong()` + immediate `ui.separator()`; shared renderer for Running/Paused/Stopped via `src/app/tabs.rs:95-105,114` | Group B3 |
| V23 | Dominant elapsed | MET (static) + operator-pending | `src/app/timer_card.rs:51-57` — `.monospace().size(style::ELAPSED_TEXT_SIZE)` (32, `src/app/style.rs:25`); fallback `--:--:--` `:20,59-64`; repaint/drain unchanged `src/app/tempus_deck_app.rs:71-85,113-115` | Groups B3/B4 |
| V24 | Hierarchy, spacing, buttons | MET (static) + operator-pending | Plain-`ui.label` Body timestamps `src/app/timer_card.rs:66-76`; section gaps 8 px `:35,37` (`style.rs:27`); inter-card 12 px `:40` (`style.rs:29`); buttons 16 px below all text sizes; state-valid sets `:78-90`; debounce `allow`→`mark_used`→queue `:92-100`, 300 ms in `src/app/debounce.rs:11,13` | Groups B3/B4 |
| V25 | Single newest-first list | MET (source/unit) + operator-pending | Merge+`sort_by_key(Reverse(id))` only in `reload_from_db` `src/app/app_state.rs:48-57`; accessor `:72-74`; one ungrouped `render_cards` call `src/app/tabs.rs:87-93`; empty text `No active timers.` `:89`; ordering tests `src/app/app_state_ordering_tests.rs:30-41,99-103` | Group D1 (newest-first incl. close/reopen) |
| V26 | Pause/resume positional stability | MET (source/unit) + operator-pending | Ordering tests assert identical id sequence after Pause and Resume (`src/app/app_state_ordering_tests.rs:73-86`); sort key = persisted id only; renderer performs no reorder | Group D2 (explicit never-moves-a-card check) |
| V27 | Stop membership | MET (source/unit) + operator-pending | Stop test `src/app/app_state_ordering_tests.rs:88-97` — active `[C,A]`, paused emptied, stopped count 1; membership rebuilt only from repository state | Group D3 (keep Q1 observation separate) |
| V28 | History both dates | MET (static) + operator-pending | `src/app/timer_card.rs:66-76` — `Started:` unconditional; `Stopped:` only in the `TimerState::Stopped` branch with `-` fallback `:73`; Body style; no buttons `:78-90` | Group B3 |
| V29 | Preloaded boot + initial builder | MET (static) | `src/main.rs:21-30` boot before NativeOptions/run_native; chain `:46-58`; `Result<(), Box<dyn Error>>` `:21`; sole `with_state` constructor `src/app/tempus_deck_app.rs:30-38` (no booting `new`); builder uses `initial_window_size(&app_state)` `src/main.rs:23-29,63-70`; exports `src/app/mod.rs:20-25` | — |
| V30 | Minimum sizing | MET (unit) | Floors `src/app/window_sizing.rs:25-28`; nonzero branch avoids `(count - 1)` underflow `:33-39`; tests `(0,0,None)==(560,320)` and one-card floor `src/app/window_sizing_tests.rs:3-16` | — |
| V31 | Larger-tab estimate, stable width | MET (unit) | `max(timer_count, stopped_count)` `src/app/window_sizing.rs:22`; `(1,3,None)==(560,696)` and width independence `src/app/window_sizing_tests.rs:18-30` | — |
| V32 | Screen cap and precedence | MET (unit) + operator-pending | `clamp_to_screen` after flooring, cap wins over floor `src/app/window_sizing.rs:43-50`; tests `(100,0,Some((800,900)))==(560,900)` and `(0,0,Some((400,300)))==(400,300)` `src/app/window_sizing_tests.rs:32-40` | Group C2 |
| V33 | First-frame API and once guard | MET (static) | `ctx.input(|input| input.viewport().monitor_size)` `src/app/tempus_deck_app.rs:56` (no `screen_rect`/`inner_rect`); one `ViewportCommand::InnerSize(Vec2)` `:63-65`; guard `:43-49`; `None` → uncapped once, no retry | — |
| V34 | Fit every launch, not every action | MET (structure) + operator-pending | Fresh constructor sets `size_applied: false` `:36`; sole fit call site is the guard `:43-49`; update order sizing→render→drain→repaint `:89-115`; no size persistence anywhere | Groups C3/C4 |
| V35 | Regression/scope guard | MET (static) + operator-pending | Drain order + running-only 250 ms repaint unchanged `src/app/tempus_deck_app.rs:71-85,89-115`; selector/heading/actions outside ScrollAreas `src/app/tabs.rs:70-76,107-116`; empty texts `:89,111,120`; no per-frame DB reads/merges/sorts (merge only in `reload_from_db`); no R6 out-of-scope feature present in `src/` | Group C5 |

## 3. Source line-count audit (max-lines rule)

| File | Lines |
|---|---:|
| `src/main.rs` | 70 |
| `src/app/tempus_deck_app.rs` | 117 |
| `src/app/mod.rs` | 25 |
| `src/app/style.rs` | 71 |
| `src/app/window_sizing.rs` | 54 |
| `src/app/window_sizing_tests.rs` | 45 |
| `src/app/tabs.rs` | 122 |
| `src/app/timer_card.rs` | 109 |
| `src/app/app_state.rs` | 132 |
| `src/app/app_state_ordering_tests.rs` | 114 |
| `src/app/debounce.rs` | 139 |
| `src/app/clock.rs` | 43 |
| `src/app/data_dir.rs` | 50 |
| `src/app/boot_error.rs` | 46 |
| `src/app/app_state_tests.rs` | 188 |
| `src/app/app_state_ticking_tests.rs` | 74 |

All `src/` files are ≤ 200 lines.

## 4. Per-task report summary

| Task | Source report | Outcome |
|---|---|---|
| 1 | `20261210-wave2-ui-polish-task1-frontend-verification.md` | STATIC PASS — attribute + cited objdump subsystem evidence; operator-pending `dist/` launch |
| 2 | `20261210-wave2-ui-polish-task2-frontend-verification.md` | PARTIAL at review HEAD (FE-T2-01 public-exposure omission) → **adjudicated RESOLVED: R2.1/V21 amended to private `mod style;`**; V22–V24 static MET; visuals operator-pending; FE-T2-02/03 registered |
| 3 | `20261210-wave2-ui-polish-task3-frontend-verification.md` | STATIC/UNIT PASS — R3 + V25–V27 MET; `sort_by_key(Reverse)` plan delta already accepted in simplification review; operator-pending visuals |
| 4 | `20261210-wave2-ui-polish-task4-frontend-verification.md` | STATIC PASS — R4-1..R4-9 MET, 0 FAIL; V28 operator-pending |
| 5 | `20261210-wave2-ui-polish-task5-frontend-verification.md` | STATIC/UNIT PASS — R5 + V29–V33 + static V35 MET; Q-T5-01/02/03 registered with escalation rules; cap/scroll/relaunch operator-pending |

## 5. Issues register

| ID | Origin | Summary | Status | Disposition |
|---|---|---|---|---|
| Q1 | Wave 2 Task 4; carried | Paused-only Stop may leave a stale card until the next interaction (no follow-up repaint when the post-drain state has no Running timers). NOT runtime-reproduced. | **OPEN — ESCALATED (do NOT fix)** | Any fix requires a planner-approved repaint-semantics amendment + full gate. Group A5 operator check exists to reproduce it. |
| FE-T2-01 | Task 2 report §3 | Required public style-module exposure absent (`mod style;` private vs original R2.1 wording). | **RESOLVED (spec amended)** | R2.1/V21 revised 2026-12-10 to private `mod style;` + `super::style` consumers, no same-name re-export. No code change required; amendment is committed in this task (§4 of the implementation plan). |
| FE-T2-02 | Task 2 report §3 | Task 2 docs commit `0e2276f` modified `.agent/` docs despite the deferred-docs boundary. | **ACCEPTED** | Content matches the implemented reality; Task 6 consolidates rather than reverts; recorded as an accepted process deviation. |
| FE-T2-03 | Task 2 report §3 | `docs/egui-ui-conventions.md` still had 8 px `CARD_SPACING` and singular timestamp wording. | **RESOLVED** | Fixed in this task's conventions pass (§6 of the implementation plan). |
| T3 sort-call delta | Task 3 report | Plan pinned `sort_by(|a,b| b.id().cmp(&a.id()))`; HEAD uses `sort_by_key(Reverse(id))`. | **ACCEPTED** | Equivalent ordering for unique ids; already accepted in `.kilo/plans/20261210-wave2-ui-polish-task3-simplification.md`. |
| T3 optional hardening | Task 3 report | (a) cold-boot mixed-state ordering is structural, not directly unit-seeded; (b) stop test asserts History count, not exact stopped id. | **OPEN — optional, not a blocker** | Only if a later planner sanctions a test-hardening TODO; requires a gate rerun then. No production-code change indicated. |
| Q-T5-01 | Task 5 report §3 | Fixed 176 px card estimate not validated against real 1–3 card layouts; renderer adds `CARD_SPACING` after the last card while the formula models `count - 1` gaps. | **ACCEPTED RISK (escalation rule fixed)** | Operator validates fit at 0/1/2/3 cards + History-larger + long names (Group C1). If drift is visible: capture measured heights, escalate; planner amends R5.2 constants/formula. NEVER tune constants locally. |
| Q-T5-02 | Task 5 report §3 | Monitor cap is applied to inner size with no native-chrome/work-area allowance. | **OPEN — operator-pending** | Group C2 checks outer bounds on small/high-DPI monitors. If the outer window exceeds usable bounds: escalate for a planner amendment (work-area cap), preserving cap-after-floor precedence. |
| Q-T5-03 | Task 5 report §3 | Missing first-frame monitor info leaves a long list uncapped (one-shot guard forbids retry; 100-card uncapped height 18932 px pinned by test). | **ACCEPTED RISK (by R5.3 design)** | Group C2 confirms capped launches in practice. If an uncapped launch occurs: escalate for a spec amendment (defer the fit until monitor data exists, or an approved pre-launch monitor query). No polling/retries under the current contract. |
| Clippy `--all-targets` gap | Wave tooling | `scripts/dev-checks.sh` runs clippy without `--all-targets`; `#[cfg(test)]` code is not linted. | **OPEN — known gap, do not fix** | Recorded in `docs/egui-ui-conventions.md` §9; harness changes are out of scope. |
| Q2 APPDATA fallback | Wave 2 Task 1 | Missing/blank `APPDATA` falls back to the launch directory (matches approved plan, diverges from spec wording). | **OPEN — deferred** | Policy clarification deferred to a later wave/planner. |

## 6. Out-of-scope / deferred

| Item | Wave |
|---|---|
| README stale notes (`README.md:141` "planning-stage draft"; `README.md:178-179` "app implementation is not started") | Wave 6 docs pass |
| Wave 5 manual window-size retention ("keep my size") setting | Wave 5 |
| Vertical ↔ horizontal layout switch (reuses `fit_window_to_content` hook) | Wave 5 |
| Info window (name/comment editing, pause/resume event list), backdating input | Wave 3 |
| Exit-confirm dialog, crash-checkpoint restore prompt | Wave 4 |
| Settings tab content (segment visibility, layout, exit behavior, rate defaults) | Wave 5 |
| Hourly-rate UI on cards (rate + live total) | Later wave |
| History search/filter/deletion | Future |
| CHANGELOG entries | After MVP v1.0.0 (Wave 6) |

README check (Task 6, check-only): the Step 2.2 re-check confirmed both stale notes are still present — `README.md:141` still calls `architecture.md` a "planning-stage draft until Wave 0/1", and `README.md:178-179` still say "the app implementation is not started". `README.md` was NOT edited; the refresh belongs to the Wave 6 docs pass.

## 7. Operator manual-validation checklist

**Group A — carried Wave 2 runtime checks (still relevant):**

1. Click "New timer" and leave idle — running readout advances by itself (~250 ms repaint cadence, no mouse input).
2. Pause — readout freezes while idle; Resume — ticking restarts.
3. With only paused/stopped timers or no timers, idle — no readout changes, no recurring repaint.
4. Debounce: a just-clicked button re-enables ~300 ms later ONLY while at least one timer is Running; in paused-only/empty states the re-enable appears on next interaction.
5. Q1 reproduction check (escalated): paused-only session → click Stop once → leave idle → card must disappear to History WITHOUT further interaction; repeat after pausing the last Running timer. If the stale card reproduces, report it — do not patch.

**Group B — UI polish visual checks (V20 re-check + V21–V24, V28):**

1. **V20 re-check:** launch `dist/tempusdeck.exe` (after the planner copies the fresh release exe in step 6 of the global plan) — TempusDeck GUI opens with NO console/cmd window.
2. App-wide readability: ordinary labels, empty states, ISO timestamps visibly larger with default egui fonts/colors/theme (V21).
3. Card hierarchy: strong Heading name + immediate separator; clearly dominant 32 px monospaced readout; Body-size timestamps (Started always; Stopped additionally on stopped cards); smaller full-label tertiary buttons; 8 px section / 12 px inter-card spacing (V22–V24, V28). Include a long timer name and long elapsed value; check the 32 px readout for clipping/truncation/wrapping at default and narrowed widths — if a defect appears, capture the window size/readout and report it (no layout change during validation).
4. Running readout ticks, paused/stopped frozen, debounce disable/enable visible on real buttons.

**Group C — window sizing checks (Task 5 additions, Q-T5-01/02/03 + V32/V34/V35):**

1. **Fit-to-content (Q-T5-01):** launch separately with 0, 1, 2, 3 active cards, and with History the larger list; include long names and both timestamp lines. Compare against 320 / 320 / 508 / 696 px estimates; the final card and its buttons/dates must be fully visible without initial scrolling when below the monitor cap. If drift: record measured worst-case heights and report (planner amends R5.2; never tune constants locally).
2. **Screen bounds (Q-T5-02/Q-T5-03):** long list on a normal monitor AND a small/high-DPI monitor with the taskbar visible — outer window stays fully on screen, title bar and controls reachable, list scrolls to the final card; confirm the capped size is actually received on the first frame.
3. **Relaunch refit (V34):** manually resize, close, reopen with unchanged data — fit runs again; manual size is NOT retained; empty/small data opens at the floor.
4. **No in-session auto-resize (V34):** create, pause, resume, stop, switch tabs — the window never auto-resizes within a session.
5. **Regression pass (V35):** selector/headings/New timer stay visible and outside the scrolling list; empty texts exact (`No active timers.` / `No stopped timers.` / Settings placeholder); ticking and actions behave as before; no out-of-scope UI (no info window, no settings controls, no rate labels).

**Group D — stable Running-list checks (V25–V27; FE-T6-01 correction, 4.5b):**

1. **D1 / V25 — newest-first, incl. relaunch:** create at least three timers;
   confirm ONE ungrouped Running list with the last-created card at the top
   (creation id descending, no running/paused group headings); close the app and
   reopen it — the same newest-first order must come back from the database
   (persists across relaunch). Ticking during this check is already covered by
   A1 — do not re-verify it here.
2. **D2 / V26 — pause/resume positional stability:** with at least three cards
   in mixed Running/Paused states, Pause a middle card, then Resume it. Confirm
   ONLY its readout (freeze/advance) and buttons change — neither the card
   itself nor any other card moves position. (A2 checks that pausing freezes
   the readout; D2 checks that the POSITION never changes — both are required.)
3. **D3 / V27 — stop membership and survivor order:** Stop a middle card;
   after the next rendered frame it must leave the Running list, appear in
   History, and every surviving active card must keep its previous order. Record
   any delayed disappearance in a paused-only session separately under Q1/A5 —
   do not patch repaint semantics.

## 8. Final disposition

Every V20–V35 item is MET by static/source/unit evidence or pending operator validation; V18 gate is green at HEAD `5299a57`. Q1 remains open and escalated; the three Task 5 quality risks carry explicit escalation rules.
