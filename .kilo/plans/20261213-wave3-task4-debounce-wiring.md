# Implementation Plan — Wave 3 Task 4: Debounce & Action Wiring Polish (Cycle C, sub-step 4.1b)

> Source TODO: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`, **Task 4 only**.
> Normative frontend spec (4.1a): `.kilo/plans/20261213-wave3-task4-debounce-wiring-frontend-spec.md` (V85–V101).
> Branch: `feat/wave3-timer-lifecycle-ui`. Target implementer: JUNIOR developer (50% restriction).
> Environment: host has NO Rust/Cargo; all Cargo work runs in the Docker container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).

## 1. Determination (from 4.1a spec R22 + code re-inspection by Planner)

**NO CODE CHANGES REQUIRED.** The implementation already fully satisfies Task 4's three
requirements (wired lifecycle actions, immediate persistence, 300 ms debounce). Every
static check V85–V95 and the scope guard V97 is evidenced by existing source lines and
existing tests (Section 3). No test gap was found: every test named by the spec exists
and covers exactly the required behavior. **No new test is authorized; do not invent one.**

The only Task 4 work is a **no-change verification cycle**: run the container gate (V96),
record the evidence mapping, and defer V98–V101 to wave-end operator validation.

## 2. Execution steps (in order; all verifiable)

### Step 1 — Confirm clean tree (precondition)

```
git status
```

Expected (recorded by Planner on 2026-12-13): branch `feat/wave3-timer-lifecycle-ui`,
no modified/staged files, one untracked planner artifact
`.kilo/plans/20261213-wave3-task4-debounce-wiring-frontend-spec.md` (do NOT touch,
stage, or commit it — it belongs to the 4.1a step). If additional modified files under
`src/` appear, STOP and report them to the caller before proceeding.

### Step 2 — Static confirmation (read-only; no edits)

Read-only spot-checks backing the evidence table in Section 3. If any anchor line
disagrees with the table (e.g., an `allow` call missing, an unconditional lifecycle
`ui.button`, a second `SystemTime::now()` site), STOP, do not fix, and report the
exact file/line and the failed V-item to the caller. Anchors verified by Planner:

- `SystemTime::now()` appears ONLY in `src/app/clock.rs:8` (V94 anchor).
- The only plain `ui.button(...)` in `src/app/` is the non-lifecycle Info-window
  `Close` button (`src/app/info_window.rs:154`) — allowed by design (R25/R13).

### Step 3 — Container gate (V96)

Call `alpine-vm_vm_status` FIRST (VM confirmed `running | sshReachable: true` on
2026-12-13; re-check at execution time). Then run exactly:

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Expected state:
- Exit code **0** (exit code is authoritative; cargo stderr may be missing from MCP capture).
- Log `logs/checks/dev-checks-<UTC>.log` ends with **`ALL CHECKS PASSED`** and contains
  `PASS` for all four checks: `fmt-check`, `check`, `test`, `clippy` (script:
  `scripts/dev-checks.sh:42-48`).
- `cargo test` passes all existing tests (157 tests at Wave 2 UI-polish gate; count may
  differ slightly — record the actual count; the required outcome is zero failures).

Do NOT retry-modify, re-run with different flags, or patch anything if a check fails:
STOP and report the failing check name and exit code to the caller.

### Step 4 — Report back

Return a summary to the caller containing:
1. `git status` outcome (clean-tree precondition held or not).
2. Container gate: exit code, `ALL CHECKS PASSED` yes/no, test count, log filename.
3. Confirmation that all V85–V95/V97 anchors in Section 3 were verified unchanged.
4. Explicit statement: "no code changes made → no commit made; push not performed."

## 3. Static checklist — V85–V97 mapped to code/test evidence (all pre-existing)

| Item | Requirement (spec R26) | Evidence (file:line) |
|---|---|---|
| V85 | Start-with-backdating deferred wiring: copied segments → `CreateTimer` → drain → `AppState::create_timer` → `Timer::start` → immediate save; mark-before-queue; one drain-time clock read; success-only draft reset; no renderer-owned domain call | `tabs.rs:115-121` (`add_enabled` → `mark_creation_used` → queue copy), `tabs.rs:103-112` (one `allow_creation()` per frame), `action_drain.rs:48-55` (`now_unix()` once, `reset()` only on `is_ok()`), `app_state.rs:103-120` (validate → `Timer::start` → `save` → reload) |
| V86 | Pause/Resume/Stop common wiring: `Transition(action)` gate → `TabAction::Apply` → exhaustive drain → `TimerTransition` → `AppState::apply` → repository dispatch; nothing inline or omitted | `timer_card.rs:84-97` (state-valid buttons), `timer_card.rs:99-110` (gate → mark → queue), `action_drain.rs:26-43` (exhaustive match) + `:59-67` (one `now_unix()`, `TimerTransition`), `app_state.rs:125-129`, `persistence/timer_repository.rs` `apply_transition` |
| V87 | Domain lifecycle correctness (existing unit tests) | `domain/timer_transitions.rs:61` `start_validates_inputs_and_backdates`, `:91` `lifecycle_enforces_transitions_and_records_events`, `:134` `pause_resume_cycles_record_exact_event_timestamps`; `app_state_backdating_tests.rs:11` (01:02:03 → `started_at` 1_699_996_277, elapsed `Ok(3_723)`, Started event same instant), `:47` (MM=60 rejected, no timer), `:69` (SS=60 rejected, no timer) |
| V88 | Immediate atomic persistence: timer+event in one transaction; exactly one new event + lifecycle fields per transition; rollback/no-partial-write | `persistence/timer_repository.rs` `save` / `apply_transition` (single transactions); `persistence/tests/timer_round_trip_tests.rs:7` `lifecycle_timer_round_trips_every_field`; `persistence/tests/timer_transition_tests.rs:13` `repository_transitions_match_in_memory_domain_timer`, `:55` `invalid_transition_leaves_stored_state_unchanged`, `:78` `out_of_order_transition_is_rejected_without_writing` |
| V89 | Debounce mechanics: `BUTTON_DEBOUNCE_MS` = 300; allow → `add_enabled` → `mark_used` → queue; 299 closed / 300 open; one generic path covers all three actions | `debounce.rs:22` (`= 300`), `debounce.rs:79-81` (saturating elapsed ≥ window), `timer_card.rs:99-110` (single generic `render_action_button`); `debounce_tests.rs:25-32` (`mark_used_disables_within_the_window`, 299/300) |
| V90 | Creation gate: one per-frame `allow_creation` disables HH/MM/SS + New timer together; `mark_creation_used` only on accepted click before queueing copied segments; segment edit alone does not mark or I/O | `tabs.rs:103-122`; `initial_time_input.rs:87` (per-segment `add_enabled(creation_enabled, ...)`); `debounce_tests.rs:44-54` (independence), `:56-64` (299/300 creation) |
| V91 | Disabled rendering via `ui.add_enabled` for New timer, 3 lifecycle actions, Info, Save (Save also dirty); no unconditional lifecycle `ui.button`; no click-only substitute | `tabs.rs:115`, `timer_card.rs:104` + `:115`, `info_window.rs:138`; `initial_time_input.rs:87`; only plain `ui.button` is non-lifecycle Close (`info_window.rs:154`) |
| V92 | Gate-key independence: `(i64, DebounceAction)` keys, `Transition(TimerAction)`/`OpenInfo`/`SaveDetails`, separate creation storage; domain `TimerAction` untouched | `debounce.rs:14-19` (enum), `:28-29` (key type + separate `creation_last_used`); `debounce_tests.rs:35-41` (different timers/variants), `:87-92`, `:95-99`; `domain/timer_state.rs` (no Info/Save variant) |
| V93 | OpenInfo/SaveDetails conventions: mark before queue; Save dirty-and-allowed behind `save_changes_enabled`; typing never disabled; Close non-debounced | `info_window.rs:136-151` (mark → clear error → queue copied `TimerDetailsUpdate`), `:160-166` (`save_changes_enabled` compound predicate), `:153-157` (plain Close); `debounce_tests.rs:67-84` (OpenInfo/SaveDetails 299/300) |
| V94 | Frame order + clock discipline: sizing → one display `now` → cards → info windows (same `now`) → one drain → sole guarded 250 ms repaint; Create/Apply read one extra `now`; single `SystemTime::now()` site | `tempus_deck_app.rs:108-137` (`apply_initial_window_size_once` → `now_unix()` line 111 → `tab_view.show` → `show_info_windows(ctx, now, ...)` line 130 → `drain_actions` line 131 → `request_repaint_after(250)` guarded by `has_running_timers()` line 135-137); `clock.rs:8` sole `SystemTime::now()` |
| V95 | Error/DB/performance boundaries: failure keeps debounce, no partial write, single defensive reload, no new UI; no per-frame DB read/sort/clone; stable newest-first | `action_drain.rs:100-104` (`reload_on_error`, outcome ignored), `:111-126` (snapshot sync, no unrelated clone); `app_state.rs:53-63` (rebuild only in `reload_from_db`); `app_state_tests.rs:159` `apply_an_invalid_transition_is_rejected`; `app_state_ordering_tests.rs` (pause/resume keep order) |
| V96 | Container gate | Execution step 3 (not static): `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` → exit 0 + `ALL CHECKS PASSED` |
| V97 | Scope guard: zero production/test diff; no R28 non-goal, no dependency, no unrelated file change | Execution step 1 + final `git status`/`git diff` re-check after the gate: must show no modifications under `src/` (only the pre-existing untracked 4.1a spec file) |

## 4. Git policy

- **No commit.** The verified outcome is a no-change cycle: nothing to stage. The
  untracked 4.1a spec file stays untracked (planner artifact, not part of this step).
- **Push forbidden** (git-remote-safety rule; caller explicitly forbade push).
- Only if a Planner-approved amendment later introduces changes would a commit be
  made — that path is out of scope here.

## 5. Operator checks V98–V101 — DEFERRED

V98 (backdated creation + double-click), V99 (Pause/Resume/Stop effects + restart
durability), V100 (disabled visuals/keyboard/independence), V101 (Info/Save gate smoke)
require the produced Windows executable and are deferred to wave-end operator
validation (Task 5 / 4.5a report consolidation). Do NOT attempt them in this step and
do NOT add instrumentation or debug UI to enable them. Known escalation preserved:
Q1 paused-only stale-frame hypothesis remains OPEN — never repair it silently here.

## 6. Stop rules (mandatory for the implementer)

1. Gate check fails (non-zero exit or missing `ALL CHECKS PASSED`) → STOP, report.
2. Any static anchor in Section 3 does not match the code → STOP, report file:line + V-item.
3. `git status` shows unexpected modifications under `src/` → STOP, report.
4. Never fix, redesign, or add tests on your own initiative (R22/V97 + 50% restriction).

## 7. Cross-check against source documents

- TODO Task 4 wording ("every lifecycle action wired to the domain layer, persisted
  immediately, buttons disabled a few milliseconds after use") is fully covered by
  V85–V89 evidence above; Tasks 1–3 and 5 are untouched.
- Spec R28 non-goals all honored (no Q1 fix, no Wave 4/5 work, no styling, no new tests).
- Spec R29: no open questions for the Planner; this plan only collects evidence.
