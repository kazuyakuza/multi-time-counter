# Front-end Verification — Wave 2 UI Polish, Task 3

> Critical Workflow step 4.5a. Branch `feat/wave2-ui-polish`; HEAD `0103b97`.
> Binding requirements: `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` R3,
> plus V25–V27 and the Task 3 portions of V35.
> Implementation commits reviewed: `a994a4c`, `6498c7c`, and docs-only `0103b97`.
> Verification only: no application code changed, no commits, no cargo/build commands,
> and no Windows GUI launched. `NOT-VERIFIABLE` below means operator evidence is absent,
> not that the implementation failed.

## Overall verdict

**STATIC/UNIT PASS — OPERATOR VISUAL ACCEPTANCE PENDING.** Every binding R3 static and
unit criterion is MET; there are no PARTIAL or FAIL findings. The merged Running list is
built only during `AppState::reload_from_db`, ordered solely by persisted id descending,
and rendered as one ungrouped slice. Pause/resume positional stability is therefore MET
by the required static/unit criterion. Seeing each card remain in place in the real GUI
is explicitly **NOT-VERIFIABLE / operator-pending** in this step.

The cited gate is confirmed by `logs/checks/dev-checks-20261210T202122Z.log`: 149 tests
passed, fmt/check/test/clippy exited 0, and `ALL CHECKS PASSED` appears at line 458. The
subsequent `0103b97` commit changes only `.agent/project-info/architecture.md` and
`.agent/project-structure.md`, so it does not invalidate that source/test result.

## Static and unit verdict table

| Requirement | Verdict | File:line evidence |
|---|---|---|
| R3.1 owned merged view; retain running/paused/stopped storage | **MET** | `src/app/app_state.rs:16-24` declares all four vectors; `:34-44` initializes them and reloads at construction. Existing accessors remain at `:60-66` and `:76-78`. |
| R3.1 same three repository reads, then one id-descending merge/sort | **MET** | `src/app/app_state.rs:48-57` reads Running, Paused, Stopped, clones running + paused, and sorts by `Reverse(stored_timer.id())`. No timestamp or current-state comparison enters the sort. |
| R3.1 rebuild only at boot/action/error reloads, never per frame | **MET** | The sole merge/sort body is `src/app/app_state.rs:48-57`; constructor reload is `:44`, create/apply reloads are `:98-118`, and defensive UI reload remains `src/app/tempus_deck_app.rs:51-64`. `src/app/tabs.rs` contains no merge, sort, or repository read. |
| R3.1 public slice accessor and id-derived stability contract | **MET** | `src/app/app_state.rs:68-74` returns `&[StoredTimer]`; `src/persistence/stored_timer.rs:16-18` exposes the persisted row id used by the sort. |
| R3.1 History retains existing ascending-id behavior | **MET** | `src/persistence/statements.rs:13-14` retains `ORDER BY id`; `src/app/tabs.rs:107-115` still renders only `stopped_timers()` and contains no History sort. |
| R3.2 one ungrouped Running list, replacing separate state groups | **MET** | `src/app/tabs.rs:87-105` makes exactly one `render_cards` call over `active_timers_newest_first()`. There are no Running/Paused group headings or separate group iterations. |
| R3.2 empty state reads merged slice; exact text preserved | **MET** | `src/app/tabs.rs:87-93` checks the merged slice and emits exactly `No active timers.` before rendering cards. `src/app/app_state_ordering_tests.rs:105-114` proves empty at fresh state and after the sole timer stops. No empty-state regression found statically. |
| V25 newest-first mixed running/paused unit behavior | **MET** | `src/app/app_state_ordering_tests.rs:30-41` creates distinct ids A/B/C; `:73-78` pauses middle id B and asserts `[C,B,A]`; `:99-103` proves newest creation first. Gate log `:290-295` shows all five ordering tests passing. |
| V26 Pause and Resume preserve id sequence (static/unit criterion) | **MET** | `src/app/app_state_ordering_tests.rs:73-86` asserts `[C,B,A]` after Pause and after Resume. The reload sort at `src/app/app_state.rs:48-57` depends only on immutable ids, and the renderer at `src/app/tabs.rs:87-105` performs no reordering. |
| V27 Stop removes the active id without reordering survivors; stopped storage reloads | **MET** | `src/app/app_state_ordering_tests.rs:88-97` stops B and asserts active `[C,A]`, empty paused storage, and one stopped timer. `src/app/app_state.rs:48-57` rebuilds membership from repository state. Deferred action/drain remains `src/app/timer_card.rs:95-102` and `src/app/tempus_deck_app.rs:51-64`. |
| V35 selector, heading, actions stay outside list ScrollAreas | **MET** | `src/app/tabs.rs:50-75` renders selector/separator, Running heading, and New timer before the vertical ScrollArea; only active cards enter it. History heading remains outside its ScrollArea at `:107-115`. |
| V35 action drain order and running-only 250 ms repaint semantics unchanged | **MET** | `src/app/tempus_deck_app.rs:69-93` renders, drains actions, then conditionally requests repaint; `:18-19` keeps 250 ms and `:90-93` keeps `has_running_timers` gating. `src/app/app_state.rs:88-92` still reads only `running_timers`. The Task 3 commit range has no diff for this file. |
| Frozen card/style/persistence scope; `timer_card.rs` untouched | **MET** | `git diff --exit-code a994a4c^..HEAD -- src/app/timer_card.rs src/app/style.rs src/app/tempus_deck_app.rs src/persistence` produced no diff. `a994a4c` changed only `app_state.rs`, `tabs.rs`, and the new ordering tests; `6498c7c` changed only those tests. |
| Source size and egui-free ordering logic | **MET** | `src/app/app_state.rs` is 132 lines, `src/app/tabs.rs` 122, and `src/app/app_state_ordering_tests.rs` 114 (all below 200). `app_state.rs` imports no egui type; tests use in-memory SQLite at `src/app/app_state_ordering_tests.rs:10-20`. |
| V18 gate | **MET (cited/log evidence; not rerun)** | `logs/checks/dev-checks-20261210T202122Z.log:285-290` records check pass and 149 tests; `:441` records `149 passed; 0 failed`; `:455-458` records test/clippy pass and `ALL CHECKS PASSED`. |

## Operator-only verdicts

| Requirement | Verdict | Required operator evidence |
|---|---|---|
| V25 GUI newest-first list, including close/reopen | **NOT-VERIFIABLE** | Create several timers, confirm last created is visually first, close/reopen, and confirm the same single newest-first Running list. Static constructor/reload support exists at `src/app/app_state.rs:34-57`, but no GUI observation was made. |
| V26 visual Pause/Resume positional stability | **NOT-VERIFIABLE — explicitly operator-pending** | With at least three cards, Pause and then Resume the middle card. Confirm its readout/buttons change while it and every other card stay in the same positions. Static/unit structure is MET above; visual placement was not observed. |
| V27 visual Stop membership and survivor order | **NOT-VERIFIABLE** | Stop a middle card and, after the next rendered frame, confirm it leaves Running, survivors retain order, and that timer appears in History. Keep the known paused-only next-repaint/Q1 observation separate. |
| V35 interactive empty states and ScrollArea boundaries | **NOT-VERIFIABLE** | Confirm exact empty text, and scroll a long list while selector, heading, and New timer remain outside the moving list. Static placement is MET above; interactive behavior was not observed. |

## Implementation deltas and quality issues

### Non-behavioral plan delta

- The Task 3 plan pinned `sort_by(|a, b| b.id().cmp(&a.id()))`; HEAD uses
  `sort_by_key(|stored_timer| Reverse(stored_timer.id()))` at
  `src/app/app_state.rs:55-56`. R3 requires id-descending order, not a specific sort
  call, so the spec item remains **MET**. Both forms provide the same total ordering for
  unique persisted ids. The existing simplification review explicitly accepted this
  delta (`.kilo/plans/20261210-wave2-ui-polish-task3-simplification.md:18`). No fix is
  recommended; 4.5b should record the already-reviewed plan difference.

### Low-severity optional test hardening (not acceptance blockers)

1. **Cold-boot mixed-state ordering is structural rather than directly unit-tested.**
   Existing tests construct an empty `AppState` and then create/transition timers
   (`src/app/app_state_ordering_tests.rs:30-41`); none seeds mixed persisted states before
   `AppState::new`. The same reload path makes the behavior sound, and R3's required tests
   pass, so this is not a spec failure. If later sanctioned: seed running/paused records
   in a repository, construct `AppState`, assert exact descending active ids, then rerun
   the container gate. No production-code change is indicated.
2. **Stop test checks History count rather than the exact stopped id.** At
   `src/app/app_state_ordering_tests.rs:94-96`, active survivor order is exact but History
   evidence is only `len() == 1`. If later sanctioned: assert the stopped slice contains
   `b_id`, and add a direct paused-to-stop ordering case; rerun the gate. Current static
   membership flow satisfies V27, so no implementation fix is required now.

### Carried-forward issue, not introduced by Task 3

- **Q1 paused-only stale-frame risk remains OPEN by design.** The implementation retains
  the mandated post-render drain and running-only repaint gate
  (`src/app/tempus_deck_app.rs:69-93`). Do not change it under Task 3. Operator Stop
  validation must record any paused-only delayed disappearance separately; resolution
  requires a planner-approved repaint-semantics amendment outside this verification.

## 50%-restriction / scope assessment

The implementer did not make an unauthorized structural or out-of-scope change. Commit
`a994a4c` contains only the three sanctioned source/test files, `6498c7c` only deduplicates
an ordering-test fixture, and `0103b97` only updates the two cited project documents.
`timer_card.rs`, `style.rs`, shell repaint/drain behavior, History rendering, and
`src/persistence/**` are unchanged in the Task 3 range. The equivalent sort-call delta was
already reviewed and accepted; it does not alter component boundaries or behavior.

## Final disposition

Task 3 is **accepted on static structure, unit evidence, scope, and cited gate evidence**.
Final interactive acceptance remains pending the four operator checks above, especially
explicit confirmation that Pause/Resume never moves a card. No new blocking front-end
quality issue was found, and no code fix is requested by this report.
