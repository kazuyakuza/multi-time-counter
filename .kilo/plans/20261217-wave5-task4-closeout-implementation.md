# Implementation Plan — Wave 5 Task 4: Tests, Docs & Harness Closeout (step 4.1b)

> **Source TODO:** `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md` — **Task 4** only.
> **Global plan:** `.kilo/plans/20261217-wave5-settings-hourly-rate-global.md` (Task 4 = meta/audit task, **NOT front-end** — 4.1b/4.5b only; its spec-before/verification-after requirements are satisfied by Tasks 1–3's 4.1a/4.5a cycles).
> **Executed by:** a JUNIOR implementer under 50% restriction. Every choice below is already made; do not re-derive, do not expand scope, do not duplicate existing tests, do not restructure working code.
> **Branch:** `feat/wave5-settings-hourly-rate` (pre-existing; branch creation/switch is NOT this task). **Version:** `0.4.0` (already bumped in step 3; no version change here). **Push is forbidden** (restricted to step 5).

---

## 0. Junior Restrictions (hard boundaries)

- Touch ONLY the files listed in §4 and §5. No other file may be created, edited or deleted.
- **Exactly ONE `src/` change is allowed**: `src/settings/test_helpers.rs` (§4). No production code, no new test files, no test edits.
- No push, no merge, no branch operations. No version bump (`Cargo.toml` stays `0.4.0`).
- Do not "improve", reformat or refactor any existing test, doc or code beyond the exact edits in §4/§5.
- Do NOT re-run, re-record or close any OP checklist (OP-T1-1..10, OP-T2-1..6, OP-T3-1..5) — operator Windows validation is out of container scope and stays PENDING; this task only carries them forward in the docs.
- If any step's precondition fails (a file/line does not look as described, the gate fails non-fmt), STOP and return the error output to the caller. Never improvise a fix.
- All cargo/docker commands run ONLY through the `alpine-vm` MCP (`vm_status` first). The host has no Rust/Cargo.
- Before every commit: read `.gitignore`, run `git status`, stage ONLY the files named by the step (gitignore-compliance rule). `target/` and `logs/` are gitignored — never stage them.

---

## 1. Pre-execution state (verified during planning, 2026-12-21)

- Branch `feat/wave5-settings-hourly-rate`, working tree **clean**, HEAD `38098b1` ("docs(process): mark wave 5 task 3 done and commit plan artifacts").
- `Cargo.toml` version `0.4.0`. Tasks 1, 2, 3 are `[DONE]` in the TODO file; **Task 4 is not**.
- Last green gate: Task 3's, **388 tests**, `ALL CHECKS PASSED`, exit 0 (recorded in `.kilo/plans/20261217-wave5-task3-frontend-verification.md` §6 header).
- Container-gate flake observed twice during Task 1/Task 3 gates (caller-recorded; gate logs under gitignored `logs/checks/`): stale fixtures under `target/settings-tests/` contaminated a later container run. Root cause: `unique_settings_directory` names dirs `<kind>-<pid>-<counter>`; Linux container PIDs repeat across runs, so a previous run's leftover directory can collide with a new run's fixture. Tests that WRITE clean up their own directory at the end (`std::fs::remove_dir_all`), but any test that panics mid-body (or an aborted run) leaves the directory behind, and the NEXT run's same-pid fixture then boots over a leftover `tempusdeck-settings.txt` instead of the required nonexistent file.

---

## 2. Gap analysis — TODO Task 4 bullets vs. landed state (audit result; do not re-litigate)

### 2.1 Bullet 1 — "Front-end technical spec (4.1a) before UI implementation; front-end verification report (4.5a) after"

**SATISFIED by Tasks 1–3** (global plan explicitly declares Task 4 NOT front-end). Committed artifacts:
- Specs: `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md`, `20261217-wave5-task2-orientation-frontend-spec.md`, `20261217-wave5-task3-hourly-rate-frontend-spec.md`.
- Verification reports: `.kilo/plans/20261217-wave5-task1-frontend-verification.md`, `20261217-wave5-task2-frontend-verification.md`, `20261217-wave5-task3-frontend-verification.md`.
- Remaining open items in those reports are ONLY the operator checklists: OP-T1-1..10, OP-T2-1..6, OP-T3-1..5 — all PENDING, operator scope, out of this task. NO new spec/report file is produced for Task 4.
- The three accuracy defects recorded by the Task 1 report (V30 FAIL at `architecture.md:22`, `architecture.md:349-357`, `project-structure.md:79`) are **already fixed at HEAD** (verified): `architecture.md:29` now lists `settings` in the lib exports; Data Flow item 5 (`architecture.md:415-426`) includes the settings `UpdateSettings` repaint classification; `project-structure.md:32` no longer overstates the rate-test coverage.

### 2.2 Bullet 2 — "Unit tests for the settings invariants (never-both-hidden; rate immutability; mode toggle preserving existing rate data)"

**SATISFIED — all three invariants already have tests. Zero new tests.** Exact citations:

| Invariant | Existing test evidence |
|---|---|
| Never-both-hidden | `src/time/segment_visibility.rs` inline tests (`SegmentVisibility::new(false, false)` → `TimeError::BothSegmentsHidden`; Wave 1, on `main`); `src/settings/settings_codec_tests.rs:6` `segment_codec_round_trips_every_valid_state_and_rejects_both_hidden` (storage-text rejection); `src/app/settings_choice_controls_tests.rs:9` `segment_toggle_enabled_matrix_never_allows_both_hidden` (UI enabled matrix incl. the sole-visible checkbox staying disabled AND the restoration re-validation); UI enforcement re-validated through `SegmentVisibility::new` in `settings_choice_controls.rs`. |
| Rate immutability | `src/domain/timer_editability_tests.rs:96` `rename_and_comment_leave_rate_timezone_and_events_untouched_while_running` (rate byte-identical after edits, line 103) and the stopped variant asserting `timer.hourly_rate()` unchanged (line 93); `src/domain/timer_transitions.rs:130` rate unchanged across a full pause/resume/stop lifecycle; `src/persistence/tests/timer_details_update_tests.rs` proves writes touch ONLY name/comment columns; `src/app/app_state_creation_tests.rs` (4 tests: rated create persists + survives reload AND restart; `None` unrated; invalid rate −1.0 rejected with NOTHING created; legacy create stores `None`). Domain has no rate mutator (Timer exposes only `rename`/`set_comment`) — statically proven. |
| Mode toggle preserving existing rate data | `src/app/action_drain/settings_rate_tests.rs:49` `hourly_mode_toggle_preserves_existing_timer_rates` (both toggle directions, `rate_snapshot` unchanged); `:153` `mode_toggle_never_touches_the_creation_draft`; `:122` `defaults_save_success_reconciles_the_creation_rate_draft`. Portable round-trip/precedence backing: `app_settings_store_tests.rs` (7), `app_settings_store_failure_tests.rs` (5), `portable_settings_tests.rs` (10), `settings_codec_tests.rs` (4). |

**Audit verdict:** no missing invariant test. Adding any would duplicate existing coverage (forbidden by scope).

### 2.3 Bullet 3 — "Container harness must pass"

**WORK REQUIRED (d):** one final full-gate run for the wave (§6), after the single hygiene fix of §4. Expected test count: **388 (unchanged)** — the hygiene fix adds zero tests. Record the observed count.

### 2.4 Bullet 4 — "update `architecture.md` and `project-structure.md`"

Docs agents already updated both for Tasks 1–3 (commits `127010d`, `b822f71`, `cacf6c6`). Remaining stale items found by this audit — **all must be fixed in §5**:

1. `.agent/project-structure.md` line 90: `orientation_switch_tests.rs` claimed **"137 lines"**; measured **145** (stale after the `56807c4` dedup).
2. `.agent/project-structure.md` line 168 (`test_helpers.rs` entry): must record the new at-creation clearing of §4 (docs must match the changed code).
3. `.agent/project-info/architecture.md` line ~350-351: settings-test fixture sentence must record the same clearing.
4. `.agent/project-info/architecture.md` status header (lines 3–23): enumerates only Tasks 1–3; needs the Task 4 closeout clause.
5. `.agent/project-info/architecture.md` Critical Paths "Settings invariants" bullet (lines ~534–546): cites Task 3 test files but not the never-both-hidden tests nor the domain immutability tests; add the §2.2 citations.
6. `docs/egui-ui-conventions.md` line ~507: the "unique gitignored `target/settings-tests/` dirs" clause must mention the at-creation clearing (single clause; the rest of the doc is verified current — §8 test counts and §16 settings sections all match HEAD).
7. `.agent/project-info/context.md`: "Current Work Focus" is STALE (still Wave 4); "Immediate Next Steps" item 1 ("Close out Wave 4") is stale (Wave 4 merged to `main` as `8b4d258`); a Task 4 Recent Changes entry is missing. This is the Critical Closing Step of the project-info instructions.

### 2.5 Work item (a) — stale-fixture hygiene (the ONLY code decision)

**Decision: FIX IT (not documented-accepted).** Rationale: root cause is a one-line fixture weakness in test-only code; the fix is minimal, has zero production/behavioral impact, directly removes a twice-observed gate flake, and "documented-accepted" would leave every future gate retryable-by-luck. Exact fix in §4.

---

## 3. Step 1 — Read-only audit verification (no edits; confirm §1/§2 before touching anything)

1. `git status --short` → empty; `git branch --show-current` → `feat/wave5-settings-hourly-rate`; `git log --oneline -1` → `38098b1`.
2. Open `src/settings/test_helpers.rs` and confirm it currently matches §4's "before" state (no `remove_dir_all` in `unique_settings_directory`, 25 lines).
3. Spot-check the §2.2 citations exist (open the named test files; confirm the named `#[test]` functions are present).
4. Confirm `target/` matches a `.gitignore` line (it does: `.gitignore:32`).
5. Confirm the TODO file's Task 4 heading has no `[DONE]` yet.

If any check fails → STOP, report to caller.

---

## 4. Step 2 — The hygiene fix (`src/settings/test_helpers.rs`; the ONLY src change)

**File:** `src/settings/test_helpers.rs` (currently 25 lines → ~27; far under the 200-line cap).

Replace the body of `unique_settings_directory` so that ANY pre-existing directory is removed best-effort BEFORE `create_dir_all`. Exact resulting function (keep the existing `//!` module doc and the `field_value` helper untouched):

```rust
pub(crate) fn unique_settings_directory(kind: &str) -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory = PathBuf::from("target/settings-tests").join(format!(
        "{kind}-{}-{}",
        std::process::id(),
        id
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    directory
}
```

Also amend the module `//!` doc header's first line to (append one sentence, keep the rest):

```
//! ... directories and portable field lookup. Fixture directories are cleared
//! best-effort at creation so a reused container PID can never boot a test over
//! a previous run's leftover file.
```

Pinned decisions (do not deviate):
- `let _ = std::fs::remove_dir_all(&directory);` — best-effort, error ignored. NO `expect`/`unwrap`/panic on removal (a removal failure must never mask the real test outcome) and NO error branching (single-section rule; no conditions at all).
- No change to `field_value`, no change to any caller (`portable_settings_tests.rs`, `app_settings_store_tests.rs`, `app_settings_store_failure_tests.rs`, `app_state_test_helpers.rs::fixture_portable_path` all get the self-healing behavior for free through this one helper).
- The existing per-test trailing `std::fs::remove_dir_all(&directory).unwrap();` cleanup calls stay EXACTLY as they are (their removal would change test bodies; out of scope).

---

## 5. Step 3 — Docs consistency edits (exact old→new; use the `edit` tool; no other doc change)

### 5.1 `.agent/project-structure.md`

- **Edit 1 (line 90):** old: `` (137 lines; third cap-forced `#[path]` child; 4 scenarios): `` → new: `` (145 lines; third cap-forced `#[path]` child; 4 scenarios): ``
- **Edit 2 (line 168):** old: `` `unique_settings_directory(kind)` (gitignored `target/settings-tests/`, pid+counter unique) + last-wins `field_value` lookup `` → new: `` `unique_settings_directory(kind)` (gitignored `target/settings-tests/`, pid+counter unique, ANY pre-existing directory cleared best-effort at creation — stale-fixture self-healing against PID reuse across container runs) + last-wins `field_value` lookup ``
- After the edits, re-verify the OTHER claimed line counts quoted in the file still match reality (`views.rs` 46, `window.rs` 109, `card_lists.rs` 110, `creation.rs` 41, `creation_rate_draft.rs` 75, `timer_creation.rs` 20, `creation_rate_input.rs` 67, `card_rate_row.rs` 62, `settings_tab.rs` 152, `action_drain/settings.rs` 77, `settings_test_helpers.rs` 82, `tab_action.rs` 41, `app_state.rs` 182, `timer_card.rs` 194 — all verified during planning; `test_helpers.rs` becomes ~27, no count is quoted for it beyond the description, leave it so). If one does NOT match (it changed since planning), correct ONLY that number, same pattern as Edit 1.

### 5.2 `.agent/project-info/architecture.md`

- **Edit 1 (status header, lines 8–11):** in the bold Status block, after `` implemented
and container-tested):** `` insert the clause `` Wave 5 Task 4 complete — the settings invariants audited and locked by existing tests (never-both-hidden, rate immutability, mode-toggle rate preservation), the portable-test fixture hygiene fixed, and the architecture/structure docs audited `` so the block reads "... implemented and container-tested, Wave 5 Task 4 complete — ...audited):** the timer domain model ...". Keep it ONE flowing clause; do not restructure the paragraph.
- **Edit 2 (line ~350-351):** old: `` Egui-free tests live under `src/settings/*_tests.rs` over real in-memory SQLite and real files in unique `target/settings-tests/` directories. `` → new: `` Egui-free tests live under `src/settings/*_tests.rs` over real in-memory SQLite and real files in unique `target/settings-tests/` directories (each directory is cleared best-effort at creation — stale-fixture self-healing against PID reuse across container runs, Wave 5 Task 4). ``
- **Edit 3 (Critical Paths, lines ~534–546):** inside the "Settings invariants" bullet, after the existing container-evidence list and BEFORE ``; operator GUI confirmation stays PENDING (OP-T3-1..5). ``, insert: ``. Wave 5 Task 4 audit cites the exact invariant tests — never-both-hidden: the `segment_visibility.rs` inline tests, `settings_codec_tests.rs::segment_codec_round_trips_every_valid_state_and_rejects_both_hidden` and `settings_choice_controls_tests.rs::segment_toggle_enabled_matrix_never_allows_both_hidden`; rate immutability: `timer_editability_tests.rs::rename_and_comment_leave_rate_timezone_and_events_untouched_while_running` plus the `timer_transitions.rs` full-lifecycle rate assertion, `persistence/tests/timer_details_update_tests.rs` (name/comment-only writes) and `app_state_creation_tests.rs`; mode-toggle preservation: `action_drain/settings_rate_tests.rs::hourly_mode_toggle_preserves_existing_timer_rates` and `::mode_toggle_never_touches_the_creation_draft` ``.

### 5.3 `docs/egui-ui-conventions.md`

- **Edit 1 (line ~507):** old: `` (10 real-file tests in unique gitignored `target/settings-tests/` dirs via the test-only `` → new: `` (10 real-file tests in unique gitignored `target/settings-tests/` dirs, each cleared best-effort at creation against PID-reuse leftovers — Wave 5 Task 4, via the test-only ``

### 5.4 `.agent/project-info/context.md`

- **Edit 1 — replace the ENTIRE "Current Work Focus" paragraph** (lines 5–17) with:

```
Wave 5 (Settings tab, dual portable-file + SQLite persistence, whole-app layout
orientation and per-timer hourly rate) is IMPLEMENTATION-COMPLETE on
`feat/wave5-settings-hourly-rate` (Tasks 1–3 `[DONE]`; version 0.4.0; Task 3's
container gate green — `ALL CHECKS PASSED`, exit 0, 388 tests). Task 4 (this
task) audits the settings invariants (never-both-hidden, rate immutability,
mode-toggle rate preservation — all covered by existing tests, cited in
`architecture.md`), fixes the `target/settings-tests/` stale-fixture hygiene
(pid-reuse self-healing in `src/settings/test_helpers.rs`), runs the final
wave container gate and closes the docs audit. Remaining: operator Windows GUI
validation (OP-T1-1..10, OP-T2-1..6, OP-T3-1..5 — ALL PENDING, container
success is never GUI evidence) and the Wave 5 step-5 closeout (TODO rename,
merge to `main`, push `origin` ONLY).
```

- **Edit 2 — insert ONE new bullet at the TOP of "Recent Changes"** (before the existing "Wave 5 Task 1 4.1a" bullet), pinned text (update the test count to the OBSERVED gate number from §6 before committing):

```
- Wave 5 Task 4 4.2 (2026-12-17): tests & docs closeout. The invariant audit
  found all three TODO-named invariants already tested (never-both-hidden —
  `segment_visibility.rs`, `settings_codec_tests.rs`,
  `settings_choice_controls_tests.rs`; rate immutability —
  `timer_editability_tests.rs`, `timer_transitions.rs`,
  `timer_details_update_tests.rs`, `app_state_creation_tests.rs`; mode-toggle
  rate preservation — `action_drain/settings_rate_tests.rs`); no new tests
  added. The twice-observed `target/settings-tests/` pid-reuse gate flake was
  fixed at the root: `unique_settings_directory` now clears any pre-existing
  directory at creation (`src/settings/test_helpers.rs`, test-only). Docs
  audit corrected the stale `orientation_switch_tests.rs` line count (137→145)
  and recorded the hygiene fix + invariant citations in
  `architecture.md`/`project-structure.md`/`egui-ui-conventions.md`; this
  focus paragraph and the next-steps list were refreshed. Container gate green
  (`ALL CHECKS PASSED`, exit 0, <observed> tests). No push (step 5 pending).
```

- **Edit 3 — fix "Immediate Next Steps":** delete the stale item `` 1. Close out Wave 4 (step 5 of the Critical Workflow): mark the TODO file DONE (`20261209-todo-6-wave4-persistence-recovery-DONE.md`), commit the wave's plan/artifacts, merge `feat/wave4-persistence-recovery` to `main` and push to `origin` ONLY. `` and renumber the remaining items sequentially from 1 (the operator-validation item becomes 1, Q1 item 2, fresh-exe item 3, etc.). Change item about Wave 4 (currently item 4: "Wave 4 ... its step-5 closeout is item 1 above") to read: `` 4. Wave 5 closeout (step 5) is next once Task 4 is `[DONE]`: rename the TODO file `-DONE`, commit plan artifacts, merge `feat/wave5-settings-hourly-rate` to `main` and push to `origin` ONLY. `` Do not touch any other list item's content.

---

## 6. Step 4 — Container gate (MANDATORY: a `src/` file changed)

1. Call `alpine-vm_vm_status` FIRST. If not running/SSH-reachable → STOP, report to caller.
2. Run (allowlisted `docker` prefix; single command, no chaining), `timeoutMs` = `1200000`:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. The **exit code is authoritative** (cargo stderr may be missing from the MCP capture). `ALL CHECKS PASSED` + exit 0 = green. Record the observed test count from the `test result:` lines — §5.4 Edit 2 and the completion report need it. Expected: 388 (unchanged; the fix adds zero tests).
4. **Single fmt fallback rule:** if (and only if) the ONLY failure is the fmt-check, run once `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`, then re-run the full gate exactly once. Any other failure (check/test/clippy), or a second fmt failure → STOP, return the combined output to the caller.
5. If the test count differs from 388 by anything OTHER than 0 → STOP and report (it would mean unexpected test drift; not an improvisable situation).

---

## 7. Step 5 — Commits (after a green gate; read `.gitignore` + `git status` before each; stage ONLY the named files; NO push)

| # | Files staged | Commit message |
|---|---|---|
| 1 | `src/settings/test_helpers.rs` | `test(settings): clear stale fixture directories at creation` |
| 2 | `.agent/project-info/architecture.md`, `.agent/project-structure.md`, `docs/egui-ui-conventions.md`, `.agent/project-info/context.md` | `docs: close out wave 5 task 4 audit (invariants, fixture hygiene, counts)` |

- Do NOT stage the TODO file or any `.kilo/plans/` file in these two commits (they land at 4.6 / their own steps).
- Do NOT stage `logs/`, `target/`, `dist/` or any other gitignored path. If `git status` shows unexpected modified files beyond the ones you edited → STOP, report to caller.

---

## 8. Step 6 — Task completion (this is 4.6 of the Critical Workflow)

1. Edit `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`: append ` [DONE]` to the heading `### Task 4: Front-end spec + verification + tests + docs` ONLY. Do not touch any other line (overwrite-todo-file-prevention rule).
2. Stage and commit, in ONE commit: the TODO file + this plan file (`.kilo/plans/20261217-wave5-task4-closeout-implementation.md`) + any 4.3 review/simplification and 4.5b adherence artifacts produced for Task 4 (`.kilo/plans/20261217-wave5-task4-*.md`), message: `docs(process): mark wave 5 task 4 done and commit plan artifacts`.
3. Verify `git status --short` is clean afterwards (no untracked leftovers except gitignored paths).
4. NO push, NO merge, NO TODO-file rename — those are step 5 (wave-level), out of this task.

---

## 9. Explicitly OUT of scope (do NOT do)

- Any OP checklist execution/recording (operator scope; all stay PENDING).
- Any new test file, any edit to an existing test body, any production-code change beyond §4.
- Any change to `docs/build.md`, `README.md`, `CHANGELOG.md`, `Cargo.toml/lock`, `brief.md`, `product.md`, `tech.md`, roadmap files.
- The wave-level step 5 (TODO rename, merge to `main`, push to `origin`).
- Merging or closing the three verification reports' open items.

---

## 10. Acceptance criteria (mapped to TODO Task 4 bullets)

| TODO Task 4 bullet | Acceptance | Verified by |
|---|---|---|
| Spec 4.1a before / verification 4.5a after | Satisfied by Tasks 1–3 committed artifacts; OP checklists carried PENDING | §2.1 citations; no new report expected |
| Unit tests for the three settings invariants | All three invariants cited to existing tests in `architecture.md` Critical Paths; zero new tests | §2.2 table + §5.2 Edit 3 diff |
| Container harness passes | One final green gate (`ALL CHECKS PASSED`, exit 0, observed count 388) recorded in context.md | §6 evidence + §5.4 Edit 2 |
| `architecture.md` + `project-structure.md` updated | Line-count fix, hygiene clauses, status-header clause, invariant citations, context.md refresh — all committed | §5 diffs + commit 2 |

---

## 11. Risks & rollback

| Risk | Likelihood | Handling |
|---|---|---|
| Gate flake again despite the fix (a DIFFERENT transient failure) | Low | Follow §6.4 exactly; never retry a non-fmt failure; report to caller. A same-cause `target/settings-tests/` contamination after the fix is effectively impossible (dirs are cleared at creation). |
| Docs edit anchors drift (files edited after planning) | Low | §3 Step 1 pre-checks re-verify every anchor; on mismatch STOP and report. |
| fmt-check failure on the one-file src change | Low | §6.4 single fmt fallback (the edit is rustfmt-stable by construction). |
| Test count ≠ 388 | Very low | STOP and report — signals unexpected drift, not an implementable situation. |

Rollback: revert commits 1–2 (`git revert`) — no other state is touched.

---

## 12. Handoff notes for steps 4.3 / 4.4 / 4.5b (NOT this implementer's work)

- **4.3 (code-reviewer + code-simplifier):** review scope = `src/settings/test_helpers.rs` + the four docs files. Expected review surface is tiny; the invariant-test audit (§2.2) is the reference for "no tests were added/duplicated". If a simplification touches the fixture helper, it MUST keep the best-effort clearing semantics pinned in §4.
- **4.4 (docs-specialist):** the documentation deliverable of TODO Task 4 IS the §5 pass; verify it landed and extend ONLY if a factual inaccuracy remains (no stylistic rewrites).
- **4.5b (architector adherence):** check the implementation against THIS plan; the three 4.5a verification reports' PENDING OP checklists carry forward unchanged into the wave step-5 closeout.
