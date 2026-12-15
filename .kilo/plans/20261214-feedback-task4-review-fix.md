# Task 4 Review Fix Plan — History Remove/Restore (step 4.3 code review)

- **Date:** 2026-12-14
- **Branch:** `feat/operator-feedback-batch` (working tree uncommitted)
- **Reviewer role:** code-reviewer
- **Inputs:** `.agent/todos/20261214/20261214-todo-1.md` Task 4, `.kilo/plans/20261214-feedback-task4-history-remove-restore.md`, `.kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md`
- **Gate re-verified by reviewer on the working tree:** exit 0, `ALL CHECKS PASSED`, 250 tests passed, 0 failed.

## Verdict

Implementation matches the plan and spec (R1–R22, V1–V29) except two minor items.
No structural, behavioral, DB-preservation, ordering, privacy, or scope defect was found.
Fix 1 is mandatory. Fix 2 is mandatory per spec R20 wording but exceeds a plan §6
per-file target by 3 lines and therefore needs explicit caller approval before applying.

## Fix 1 (required, trivial) — stale `tabs.rs` module header

File: `src/app/tabs.rs`, lines 1–5.

Current header still says History "is a read-only list of stopped cards", which now
contradicts the Task 4 behavior (session-only Remove per stopped card + conditional
Restore row).

Change only the module header comment (no code changes), for example:

```text
//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents — Running lists running+paused timers as cards, History
//! lists stopped cards with session-only Remove and a conditional Restore row,
//! Settings is a Wave 5 placeholder. The Running tab hosts the initial-time input
//! row above the "New timer" action. Layout switching reuses this content in Wave 5.
```

Constraints: keep the header short; do not touch `TabAction`, `TabView`, or any
rendering logic; file stays well under its 190-line target.

## Fix 2 (required per spec R20; needs caller approval for +3 lines) — debounce independence assertions

File: `src/app/debounce_tests.rs`, test
`restore_prompt_confirm_creation_and_timer_keys_are_independent` (lines 126–145).

Spec R20 requires that marking any one of prompt, confirm, creation, or Remove leaves
every unrelated key open. The current test omits three assertions:

1. After `clock.mark_history_restore_prompt_used();` (around line 129), add:
   `assert!(clock.allow_creation());`
2. After `clock.mark_creation_used();` (around line 138), add:
   `assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));`
3. After `clock.mark_used(1, DebounceAction::RemoveHistoryTimer);` (around line 142), add:
   `assert!(clock.allow_creation());`

Keep the existing assertions and blocks unchanged.

**Line-cap note (caller decision required):** adding these 3 lines makes
`debounce_tests.rs` 148 lines, exceeding the plan §6 target of 145 by 3. The hard
project rule (≤200 lines per `src/` file) is still satisfied. Per plan §6, do NOT
compress existing tests or unrelated code. Caller must either:
- approve the target overage 145 → 148 and apply Fix 2, or
- waive Fix 2 and record the three uncovered directed key pairs as an accepted gap.

Do not move the test to a new file or change `DebounceClock` code.

## Verification after applying fixes

1. Run the container gate (VM `vm_status` first):

   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Expected: exit 0, `ALL CHECKS PASSED`, 250 tests passed, fmt-check and clippy clean.
2. Confirm `git diff` contains only the `tabs.rs` header edit and (if approved) the
   three added assertions in `debounce_tests.rs`.
3. Do NOT edit docs, do NOT touch process artifacts, do NOT commit in this fix step.
