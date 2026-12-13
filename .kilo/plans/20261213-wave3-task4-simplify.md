# Simplification Plan — Wave 3 Task 4: Debounce & Action Wiring (Cycle C, sub-step 4.3 simplify half)

> **Caller context:** Cycle C was verification-only: the 4.1b plan determined
> no code changes were required, the implementer made zero modifications
> (gate exit 0, 211 tests). `git status` confirms no diff exists for this
> cycle (`?? .kilo/plans/20261213-wave3-task4-*.md` are the only pending
> items, both docs). This step therefore audits ONLY the Task-4 files
> `src/app/debounce.rs`, `src/app/debounce_tests.rs`,
> `src/app/action_drain.rs` for pre-existing, local, behavior-free
> simplification opportunities.
> Implementer: **JUNIOR under 50% restriction** — apply only §2; do not
> redesign, do not touch anything not listed. Zero behavior change.
> This step does NOT implement anything.
> **Caller option:** the single fix is a one-keyword compliance change; if
> the cycle overhead (container gate) is judged not worth it, deferring S1 to
> the next cycle that legitimately touches `debounce.rs` costs nothing and
> violates no spec point.

---

## 1. Audit results (evidence)

### 1.1 Rule sweep

| File | Lines | Findings |
|---|---:|---|
| `src/app/debounce.rs` | 86 | One violation: `pub const BUTTON_DEBOUNCE_MS` (line 22) has **zero references outside the module** (`git grep` across `src/` — only `debounce.rs` itself; module is private `mod debounce;` in `mod.rs:18`). Violates `prefer-private-members` ("public only when absolutely necessary"). All other items (`DebounceAction`, `DebounceClock`, `new`, `allow`, `mark_used`, `allow_creation`, `mark_creation_used`) are crate-used by `timer_card.rs`/`tabs.rs`/`info_window.rs`/`tempus_deck_app.rs` → `pub` justified. Bodies ≤ 5 lines, depth ≤ 2, args ≤ 2, no commented code. |
| `src/app/debounce_tests.rs` | 99 | Clean. `fake_clock`/`advance` both live; every test maps to a V-point (V89 family). No dead code. |
| `src/app/action_drain.rs` | 127 | Clean; re-audit found nothing new beyond items already adjudicated in `20261213-wave3-tasks23-simplify.md` (§1.4-3 double-pass rejected, param-object exception noted in code line 15). Bodies ≤ 14 lines, depth ≤ 2, `drain_apply` 2 args. |

### 1.2 Why the `pub` survived prior audits

- Cycle B simplify §5 declared `debounce*.rs` "clean" but its sweep was
  length/method/depth/args/commented-code — visibility surface was not
  checked.
- The keyword was carried verbatim from the Wave 2 Task 3 plan listing
  (`.kilo/plans/20261209-wave2-task3-create-timer-card.md:176`). No spec
  point pins the visibility: V89 pins the **name, value, and line**
  (`debounce.rs:22`, `= 300`) — all three are preserved by S1.
  `.agent/project-structure.md:32` and both Task-4 docs mention the constant
  by name only → doc-neutral.
- No script gate greps for the string (checked `scripts/`), and the only
  in-repo occurrences of `pub const BUTTON_DEBOUNCE_MS` are the historical
  Wave 2 plan and the source line itself.

---

## 2. Required now — S1: demote `BUTTON_DEBOUNCE_MS` to module-private (1 line)

1. Open `src/app/debounce.rs`.
2. Line 22, replace exactly:

   ```rust
   pub const BUTTON_DEBOUNCE_MS: u64 = 300;
   ```

   with:

   ```rust
   const BUTTON_DEBOUNCE_MS: u64 = 300;
   ```

3. No other change anywhere. Line count stays 86; line 22 still contains
   `= 300` (V89 citation stays accurate).

Safety (already verified, do not re-check beyond the gate):
- Constant remains used by `DEBOUNCE_WINDOW` (line 24) → no `dead_code`
  warning.
- `#[path]` test child could access it even when private; it does not
  reference it at all (uses the pinned 299/1 ms boundary literals).
- Module doc line 2 references the name textually → unaffected.

---

## 3. Gate (implementer-run, container; required before commit)

1. `alpine-vm` MCP `vm_status` first (expect running / sshReachable).
2. `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (timeout ≥ 600000 ms).
3. Expected: exit **0**, four `PASS` lines + `ALL CHECKS PASSED`, test count
   unchanged at **211** (zero test churn — the edit touches no test).

## 4. Considered and NOT changed (record so future passes do not re-open)

- `impl Default for DebounceClock` (never called — `tempus_deck_app.rs:41`
  uses `new()`): **keep**. Required by clippy's default-on
  `new_without_default`; removing it breaks the gate.
- Near-duplicate `open_info_gate_has_the_same_300ms_window` /
  `save_details_gate_has_the_same_300ms_window` (debounce_tests.rs 66-84):
  **keep separate**. Merging into a loop over the two variants would rename
  per-gate V-point tests for a 9-line saving; test-name traceability wins.
- `ActionDrain` pub param-object fields and the 3-field struct: documented
  max-args exception, already adjudicated (code comment line 15 + Wave 3
  plans). Not re-litigated.
- `synchronize_info_windows` two-pass iteration: rejected as D4 in
  `20261213-wave3-tasks23-simplify.md` §1.4-3. Not re-proposed.
- `allow`/`mark_used` 2-arg `(timer_id, action)` signatures: spec-pinned
  (Wave 2 plan line 90), compliant with max-args. Keep.

## 5. Commit (implementer, after green gate)

Stage exactly: `src/app/debounce.rs`. Single commit, message:

```
refactor(app): keep BUTTON_DEBOUNCE_MS private to the debounce module
```

No push. No docs/`project-structure.md` edits needed (name-only references,
visibility never documented).

## 6. Execution mapping (for the caller)

| Item | Where executed | Commit |
|---|---|---|
| S1 | 4.4-equivalent fix step (or defer — §0 caller option) | single `refactor(app):` above |
