# Simplification Plan — Wave 2 Task 3 (stable running-list order)

> Reviewer: simplifier agent, post-implementation step 4.3.
> Reviewed at commit `a994a4c` on `feat/wave2-ui-polish`.
> Scope: `src/app/app_state.rs`, `src/app/tabs.rs`, `src/app/app_state_ordering_tests.rs`.
> Binding constraints: zero behavior change; D-D fixed (merge site in
> `reload_from_db` only, id-descending, accessor shape); frozen card metrics;
> no Tasks 4–6 touch; gate must stay green; ≤200 lines/file.
> Target implementer: JUNIOR developer under 50% restriction — execute the
> single step below exactly; no judgment calls, no other edits.

## 1. Findings summary

| # | Candidate | Verdict |
|---|---|---|
| 1 | `newly_created_timer_appears_first` body duplicates the `three_timer_state` fixture verbatim (same timestamps, same id reads) | **FIX — Step 2 below** (only genuine simplification found) |
| 2 | Merge clones: `running_timers.clone()` + `extend(paused.iter().cloned())` | REJECT — each `StoredTimer` is already cloned exactly once; no cheaper form exists while `running_timers`/`paused_timers` keep their own Vecs (accessors pinned by D3-1). A `chain().cloned().collect()` rewrite saves one intermediate allocation only, deviates from the pinned D3-2 merge shape, and the lists are tiny. No value. |
| 3 | `sort_by_key(\|t\| Reverse(t.id()))` vs plan-pinned `sort_by(\|a,b\| b.id().cmp(&a.id()))` | ACCEPT AS-IS — implementer deviation; both are stable sorts with the identical total order (ids unique rowids). Reverting is pure churn. Observation only. |
| 4 | Helper duplication `in_memory_repository`/`sources` across 3 `#[path]` test files | REJECT — explicitly sanctioned by D3-5 (precedent `app_state_ticking_tests.rs`); `app_state_tests.rs` must not be modified; a shared fixture module is a structural change outside a 50%-restricted implementer's remit and outside the fixed plan. |
| 5 | `pub` on `active_timers_newest_first()` accessor | REJECT — pinned `pub fn` by D3-3 and consistent with the sibling list accessors (`running_timers`/`paused_timers`/`stopped_timers` are all `pub`). Binary crate; no API-surface cost. |
| 6 | `running_timers()`/`paused_timers()` accessors unused by production code after the tabs.rs change | REJECT — kept unchanged by binding D3-1; heavily used by tests; removal is Task-plan scope, not simplification. Flag to caller as a possible future cleanup only. |
| 7 | Double accessor call in `render_active_cards` (empty-check + render) | REJECT — D3-6 pins the direct-pass shape (no local `let` binding); the History tab already uses the identical pattern (lines 110/114); getter calls are trivial. |
| 8 | Line counts / method length / nesting / dead code / commented code | CLEAN — 132 / 122 / 120 lines (cap 200); longest new body 9 lines; max depth 1; `has_active_timers` fully deleted; no commented code; rustfmt/clippy clean at gate. |

## 2. Change (single step, fully specified)

File: `src/app/app_state_ordering_tests.rs` — ONLY this file.

Replace the whole `newly_created_timer_appears_first` test (current lines 99–109):

```rust
#[test]
fn newly_created_timer_appears_first() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_010)).unwrap();
    let a_id = state.running_timers()[0].id();
    let b_id = state.running_timers()[1].id();
    state.create_timer(UnixSeconds::new(1_700_000_020)).unwrap();
    let c_id = state.running_timers()[2].id();
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}
```

with exactly:

```rust
#[test]
fn newly_created_timer_appears_first() {
    let (state, a_id, b_id, c_id) = three_timer_state();
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}
```

Equivalence (verified by reading `three_timer_state`, lines 30–41): identical
`AppState::new` call, identical three `create_timer` timestamps
(`1_700_000_000/010/020`), identical id reads
(`running_timers()[0..2].id()` after all three creations — `running_timers`
is `ORDER BY id` ascending, so `[0]=a, [1]=b, [2]=c` in both versions).
Sequence of DB effects is byte-identical; only the duplicate lines are removed
(-7 lines). Test name and assertion unchanged.

Do NOT touch: any other test, any helper, imports, module doc, or any other file.

## 3. Verification (implementer runs in order)

1. Host read: `src/app/app_state_ordering_tests.rs` is now 113 lines (≤200).
2. Container gate (alpine-vm MCP, one command per call):
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   Success: exitCode 0 AND `ALL CHECKS PASSED`; still 149 tests (no test removed).
3. Commit (single, after gate green):
   `git add src/app/app_state_ordering_tests.rs`
   `git commit -m "test(app): reuse the three-timer fixture in the newest-first ordering test"`
   Never stage `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
   (unstaged spec revision, Task 6 cycle) or untracked `.playwright-mcp/`.
   No push. No TODO file edit.

## 4. Escalation rules

- Gate red after 1 fix cycle on this file → STOP, report to caller.
- Anything requiring edits outside `app_state_ordering_tests.rs` → STOP (out of
  scope for this plan).
