# Task 3 Front-end Technical Specification — Hourly Rate Mode (Per-Timer Behavior)

- **Workflow step:** 4.1a only
- **Date:** 2026-12-17
- **Authority:** `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`, Task 3 only (wave context header applies)
- **Branch/version context:** `feat/wave5-settings-hourly-rate`, Cargo package `0.4.0`
- **Status:** normative implementation specification except for the explicitly open decisions D1–D4, which the Task 3 4.1b plan must resolve
- **Step boundary:** no implementation, `src/` edit, container gate run, TODO edit, or commit is performed by this document
- **Predecessors:** Task 1 spec `20261217-wave5-task1-settings-tab-frontend-spec.md` (mode + defaults, R5) and Task 2 (orientation switch) are DONE and remain binding; this spec consumes their outputs, it does not re-open them

## 1. Scope and technical baseline

Task 3 completes the per-timer half of Hourly Rate Mode: a rate decision captured **only at timer start**, the rate **immutable afterwards**, live cost on rated cards, and verified info-window wiring. The app-level mode, defaults `¤`/`0.0`, validation, explicit Save, dual persistence and the five settings gates are Task 1 deliverables and are **not** re-specified here.

**Verified baseline (source-checked at specification time):**

| Concern | Verified state | Task 3 consequence |
|---|---|---|
| `Timer` (`src/domain/timer.rs`) | holds `hourly_rate: Option<HourlyRate>`; `Timer::start` maps `request.hourly_rate: Option<f64>` through `HourlyRate::new`; only accessors are `rename`/`set_comment`/`apply_transition` — **no rate setter exists** | domain change is **zero**; this spec pins that absence as the immutability proof |
| `TimerStartRequest` / `TimerRecord` | already carry `hourly_rate: Option<f64>` | no DTO change |
| Persistence | `timers.hourly_rate REAL` column, `INSERT_TIMER_SQL` stores it (`currency_symbol` is inserted as constant `NULL`); round-trip tests exist (`timer_round_trip_tests.rs`, `timer_details_update_tests.rs`) | no schema change; `currency_symbol` stays `NULL` (D1) |
| `AppState::create_timer` (`src/app/app_state.rs` L120–137) | builds `TimerStartRequest` with `hourly_rate: None` hardcoded | the only production creation path; gains the rated variant |
| `TabAction::CreateTimer { initial_segments }` (`src/app/tab_action.rs`) | single creation action, drained by `ActionDrain::drain_create` | gains the per-timer rate decision payload |
| Creation gate | `DebounceClock::allow_creation`/`mark_creation_used` (300 ms global), already drives the three segment editors AND `New timer` (`tabs.rs` L86–95, V46) | **reused unchanged** for the rate controls; `debounce.rs` is at its 200-line cap and gains **nothing** |
| `counted_cost` (`src/app/info_window_state.rs` L183–191) | egui-free derivation: `Ok(None)` without a rate, else `rate × counted_seconds/3600`; `elapsed_seconds` excludes the current pause and is final after Stop | reused verbatim for the card live total — no new cost math |
| Info window (`info_window_details.rs`) | rate row `Hourly rate: {amount:.2} / hour` and cost row `Cost: {amount:.2}` / `Cost: unavailable` already render when a rate exists | display wiring is **already complete**; Task 3 verifies, it does not rewrite (D2) |
| Settings cache | `AppState::settings()` (pub(crate)) exposes `hourly_rate_mode_enabled()` and `hourly_rate_defaults()`; defaults retained even while the mode is off (Task 1 R5) | the creation row and card symbol read the cached snapshot only |
| Session drafts | `InitialTimeDraft` (shell-owned, reset only after create success V44/V45) and `SettingsSession` drafts with reconcile-on-defaults-save | the new rate decision draft mirrors both patterns |

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| State/rendering | egui-free shell-owned creation draft beside `InitialTimeDraft`; thin renderers; all mutation in `ActionDrain`/`AppState` |
| Domain | **unchanged** — `Timer::start`/`TimerStartRequest`/`HourlyRate` used as-is |
| SQLite | **unchanged** — existing `hourly_rate` column and statements; no schema/`SCHEMA_VERSION` change |
| Styling | existing tokens only; **zero new `style.rs` tokens** (R13) |
| Validation | egui-free tests and the existing container gate after implementation; real Windows GUI behavior is operator-validated |

Existing behavior remains binding: the two post-drain repaint call sites, renderers queue-only, boot-cached settings reads, creation gate semantics, V44/V45 draft-reset-after-success, info-window snapshot synchronization, mode-toggle preservation (Task 1's `hourly_mode_toggle_preserves_existing_timer_rates`), and the Task 2 orientation switch.

### Explicitly out of scope

- **Task 1 rework:** settings tab controls, defaults persistence, portable file mechanism (D1–D4 of Task 1), the five settings gates.
- **Task 4:** consolidated wave tests/docs audit, `architecture.md`/`project-structure.md` final audit, TODO closeout.
- Editing a rate after start (UI or API), adding a rate to an existing timer, removing a rate from a timer, per-timer symbol storage, schema changes, real-currency handling, localization, changelog/roadmap changes.
- History Remove/Restore, checkpointing, exit flow, geometry, ordering — except the mechanical fixture adaptations listed in R15.

## 2. Fixed design decisions and 4.1b decision inputs

### 2.1 Fixed decisions

1. **One creation action, extended payload:** `TabAction::CreateTimer` gains a second field `hourly_rate: Option<f64>` (the resolved per-timer decision, copied at click). No sibling variant, no second drain arm, no sentinel ids.
2. **Decision type beside `InitialTimeDraft`:** new egui-free shell-owned `CreationRateDraft { use_rate: bool, rate_value: f64 }` in its own file. Seeded at boot from the cached default rate; reconciled on successful `HourlyRateDefaults` save; reset (checked + current default rate) only after a full create/save/reload success — mirroring `InitialTimeDraft` reset (V44/V45) and `SettingsSession::reconcile_defaults`.
3. **Pre-fill is the live default:** the DragValue pre-fills from the current cached `hourly_rate_defaults().rate()`, so a defaults save followed by a creation pre-fills the new default. Mode toggles never touch the draft; the row is hidden while the mode is off and the draft is retained.
4. **Resolution at click:** `CreationRateDraft::resolved_rate() -> Option<f64>` returns `None` when unchecked or invalid, `Some(amount)` when checked and `HourlyRate::new` accepts. Unchecked ⇒ payload `None` ⇒ timer stored without a rate. An invalid checked draft is unreachable through the UI (custom parser blocks invalid commits); `None` is the defensive outcome, with no error surface.
5. **AppState gets a rated variant without touching 20 test call sites:** new egui-free DTO `TimerCreation { initial_segments: OffsetSegments, hourly_rate: Option<f64> }` (public fields, the established DTO exception) and new `AppState::create_rated_timer(now, creation)`. The existing `create_timer(now, initial_segments)` stays, delegating with `TimerCreation::without_rate` — all existing app-state tests compile unchanged.
6. **Domain and persistence untouched:** `Timer::start` already validates and stores the rate; the repository already persists it. No `src/domain/` or `src/persistence/` file changes. The immutability guarantee rests on the **verified absence of any rate mutator** on `Timer` (only `rename`, `set_comment`, `apply_transition` mutate, and the existing editability/transition tests prove the rate survives them).
7. **Card live total reuses `counted_cost`:** one additional read-only row on the card, rendered only when `timer.hourly_rate()` is `Some`, positioned immediately after the `From:` row; text format and freeze semantics pinned in R5. No new cost calculation anywhere.
8. **Info window is already complete:** rate/cost rows exist and snapshot synchronization carries the rate. Task 3 adds **zero** info-window code; verification-only (D2).
9. **Debounce reuse:** the whole creation interaction — segments, rate checkbox, rate DragValue, `New timer` — is gated by the existing single creation gate. No new `DebounceAction`, no sentinel timer id, no change to `debounce.rs` (which is at its 200-line cap).
10. **Cap-forced extractions decided up front:** `AppState` (199/200 lines) gets its creation methods moved to a new private child `app_state/creation.rs`; `timer_card.rs` (190/200) delegates the new row to a new crate-private `card_rate_row.rs`. Both are **mandatory**, not optional refactors (R15).

### 2.2 Open architect decisions D1–D4 — mandatory Task 3 4.1b outputs

These are decision inputs, not implementer latitude. The 4.1b plan must pin every choice and the corresponding operator step before coding.

| ID | Decision | Candidate options and constraints |
|---|---|---|
| **D1** | Display money-symbol source vs the always-`NULL` `currency_symbol` column | **Recommended:** display uses the *current* cached `hourly_rate_defaults().symbol()` on both card and info surfaces; the stored per-timer value remains the amount only and `currency_symbol` stays `NULL` — no schema change, and Task 1 already retains defaults while the mode is off so rated timers keep a displayable symbol. Alternative (rejected for Task 3): populating `currency_symbol` per timer — requires a schema/insert change and a new immutability story. The plan must state explicitly that symbol changes do not alter stored amounts. |
| **D2** | Info-window symbol unification | The existing info-window rows show the bare amount (`Hourly rate: 25.00 / hour`) without a symbol. **Recommended:** leave them unchanged (pre-Task 3 surface, minimal diff). Alternative: prepend the symbol for visual consistency with the card row. Either way the rate/cost *presence semantics* (rows only when a rate exists, `Cost: unavailable` on error) are frozen. |
| **D3** | Launch height estimate for the conditional creation rate row | The rate row adds ≈32 px of Running-tab chrome only while the mode is enabled. **Recommended:** no change to `WINDOW_VERTICAL_CHROME`/`INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` (frozen constants; the estimate is already approximate). Alternative: a mode-dependent estimate. The plan must record the accepted estimate-drift risk rather than tune a constant. |
| **D4** | ActionDrain fixture adaptation strategy | Adding one `creation_rate_draft` field touches ~30 struct-literal fixtures across 8 `#[path]` test files. **Recommended:** mechanical per-site field addition; if any touched test file would exceed 200 lines, introduce one shared fixture constructor in that file's existing helpers child. The plan must recheck line counts and name any helper. |

## 3. Component, state, and module contracts

### 3.1 New egui-free files

| File | Required responsibility |
|---|---|
| `src/app/creation_rate_draft.rs` **new** | Private-field `CreationRateDraft { use_rate: bool, rate_value: f64 }`. Methods: `new(default_rate)`, `use_rate()`, `rate_value()`, `set_use_rate(bool)`, `rate_value_mut() -> &mut f64`, `resolved_rate() -> Option<f64>` (None when unchecked or `HourlyRate::new` rejects), `reconcile_rate(default_rate)` (changes only the amount), `reset(default_rate)` (checked + default amount). No egui, clock, repository, or settings-store access. |
| `src/app/creation_rate_input.rs` **new** | Thin renderer for the creation rate row: param object `CreationRateInput<'a> { draft: &'a mut CreationRateDraft, money_symbol: &'a str, creation_enabled: bool }`; `show(ui)` renders one `horizontal_wrapped` row — checkbox `Hourly rate`, read-only Body label of `money_symbol`, then the pinned DragValue. Calls the named compound-predicate helper; queues nothing (the checkbox mutates the draft; the payload resolves at `New timer` click). |
| `src/app/card_rate_row.rs` **new** | Crate-private card rate/total row. Egui-free pure builder `rate_row_text(money_symbol, rate_amount, cost_result) -> String` plus the thin renderer `show_rate_row(ui, timer, now, money_symbol)` that early-returns when `timer.hourly_rate()` is `None` and otherwise labels the built text with `style::TIMER_TIMESTAMP_TEXT_SIZE`. Imports `counted_cost` from `info_window_state`; no cost math of its own. |
| `src/app/timer_creation.rs` **new** | egui-free DTO `TimerCreation { initial_segments: OffsetSegments, hourly_rate: Option<f64> }` with public fields (DTO exception, like `TimerStartRequest`) and `without_rate(initial_segments)`. No behavior. |
| `src/app/app_state/creation.rs` **new private child** | Holds `create_timer` and `create_rated_timer` (moved from `app_state.rs`). One `InitialOffset::from_segments` validation, one `TimerStartRequest` build, one save, one reload — unchanged mechanics, `hourly_rate: creation.hourly_rate`. |
| `src/app/creation_rate_draft_tests.rs` **new** | `#[path]` suite of `creation_rate_draft.rs` (R16 items 1). |
| `src/app/card_rate_row_tests.rs` **new** | `#[path]` suite of the pure text builder (R16 item 6). |

### 3.2 Modified files (pinned diffs)

| File | Required change |
|---|---|
| `src/app/tab_action.rs` | `CreateTimer { initial_segments: OffsetSegments, hourly_rate: Option<f64> }` — doc comment updated to "rate decision copy; `None` = unchecked/unrated". |
| `src/app/tabs.rs` | `TabView` gains `pub creation_rate_draft: &'a mut CreationRateDraft`; `show_creation_controls` reads `self.app_state.settings().hourly_rate_mode_enabled()` and renders `CreationRateInput` between the initial-time row and the `INITIAL_TIME_ACTION_SPACING` gap; `show_new_timer_button` resolves the payload via `self.creation_rate_draft.resolved_rate()` into the extended variant. |
| `src/app/tempus_deck_app.rs` | Owns `creation_rate_draft: CreationRateDraft` initialized in `with_state` from `app_state.settings().hourly_rate_defaults().rate().amount()`; passes it to `TabView` and `ActionDrain`. |
| `src/app/action_drain.rs` | Gains `pub creation_rate_draft: &'a mut CreationRateDraft`; `drain_create(creation: TimerCreation)` calls `create_rated_timer`, and on full success resets both drafts via a named helper (`initial_time_draft.reset()` + `creation_rate_draft.reset(default_rate)`); failure preserves both. |
| `src/app/action_drain/settings.rs` | On successful `HourlyRateDefaults`, additionally `creation_rate_draft.reconcile_rate(default_rate)` beside the existing `reconcile_defaults`. Mode/segment/orientation/exit successes never touch the creation draft. |
| `src/app/app_state.rs` | Keeps the module doc, declares `mod creation;`, loses the two creation method bodies (moved to the child). Public signatures unchanged (`create_timer` still two args; `create_rated_timer` two args). |
| `src/app/timer_card.rs` | Param object gains `pub money_symbol: &'a str`; `render_timestamps` calls `card_rate_row::show_rate_row` immediately after the `From:` label. Nothing else changes. |
| `src/app/tabs/card_lists.rs` | `render_cards` captures `let app_state: &'a AppState = self.app_state;` (same borrow pattern as `timers_of`) and passes `money_symbol: app_state.settings().hourly_rate_defaults().symbol()` into every card — zero per-card allocation. |
| `src/app/mod.rs` | Declares the four new app modules privately. |
| Test fixtures | Mechanically: every existing `ActionDrain { … }` literal and the two `CreateTimer { … }` literals in `action_drain_repaint_tests.rs` gain the new field/argument (D4). No assertion is weakened. |

### 3.3 Explicitly unchanged files

`debounce.rs` (at cap — zero changes), `settings_hourly_rate.rs`, `settings_session.rs`, `info_window_details.rs`, `info_window_state.rs` (`counted_cost` reused, not edited), `style.rs`, `window_sizing.rs`, `initial_time_draft.rs`, `initial_time_input.rs`, all of `src/domain/`, all of `src/persistence/`, `settings/`.

## 4. Normative requirements

### R1 — Mode OFF by default; creation row gated on the cached mode

- The mode is an app setting, OFF by default — already stored and saved by Task 1; Task 3 adds no mode storage.
- While `hourly_rate_mode_enabled()` is `false`, Task 3's UI is completely absent: no rate checkbox, no DragValue, no symbol label, no extra spacing artifact, and no new empty state anywhere in Running/History.
- While enabled, the creation rate row renders on the Running tab only, inside the existing creation-controls block, outside every card `ScrollArea` (same placement rule as the initial-time row).
- The row reads the boot-cached snapshot per frame; no per-frame DB/file read is introduced.

### R2 — Pre-fill and the per-timer decision happen only at start time

- When the mode is enabled and the user opens the Running tab to start a timer, the rate editor is pre-filled with the current cached default rate and the checkbox starts **checked**.
- The user may uncheck the checkbox (timer will have NO rate) and/or modify the amount **for that timer**, at start time only.
- The decision is captured when `New timer` is clicked, as a copied `Option<f64>`; later draft edits cannot alter a queued action.
- The rate is IMMUTABLE afterwards: after creation there is no UI surface anywhere (card, info window, Settings) that can change or remove a timer's rate; this is enforced by the domain having no rate setter (R3), not by UI disabling alone.

### R3 — Immutability is pinned at the domain boundary

- **Static proof (pinned):** `Timer` exposes no rate mutator. Its only mutating methods are `rename`, `set_comment`, and `apply_transition`; `hourly_rate` is written exactly twice — in `Timer::start` from `TimerStartRequest` and in `from_record` from `TimerRecord`. Task 3 must not add a setter, a builder method, or a persistence-level rate update. If an implementer believes a rate change is needed, that is a specification deviation requiring planner escalation.
- The existing domain suites remain authoritative and must pass unchanged: `timer_editability_tests.rs` (rate survives rename/comment edits in every state), `timer_transitions.rs` (rate survives the full Running→Paused→Resumed→Stopped lifecycle), `timer_round_trip_tests.rs` (rate survives save/rehydrate).
- New rated creation flows go through the same `Timer::start` validation; an invalid payload (`-1.0`, NaN, infinite) fails at the domain boundary and creates nothing.

### R4 — Unchecked ⇒ no rate stored ⇒ no rate/cost display anywhere

- An unchecked creation stores `hourly_rate = NULL` and the rehydrated `Timer` has `hourly_rate() == None`.
- Such a timer shows **no** rate/cost content: no card rate row (`card_rate_row` early-returns on `None`), no info-window rate/cost rows (existing `let Some(rate) … else return`), no symbol, no zero-amount row, no "rate: none" placeholder — even while the mode stays enabled.
- Mode toggling never adds or removes rate data on any timer (Task 1's preservation test stays green; no Task 3 code path touches stored rates).

### R5 — Card rate/total row: position, exact text, live and frozen semantics

For a timer whose `hourly_rate()` is `Some`, one additional read-only row renders on **every** card (Running, Paused, and Stopped/History), immediately after the `From:` row and before the optional `To:` row. Exact composition (egui-free builder `rate_row_text`):

```text
rate_part  = format!("{} {:.2}/h", money_symbol, rate_amount)
total_part = match counted_cost(timer, now) {
    Ok(Some(cost)) => format!("{} {:.2}", money_symbol, cost),
    Ok(None) | Err(_) => "unavailable".to_string(),
}
row = format!("Rate: {} — Total: {}", rate_part, total_part)
```

Example with defaults `¤` and a 25.00 rate: `Rate: ¤ 25.00/h — Total: ¤ 12.50`.

- `money_symbol` is the current cached default symbol (D1). The `{:.2}` precision is the named constant `MONEY_DECIMAL_PLACES: usize = 2` local to `card_rate_row.rs` (same value as `info_window_details`'s existing constant; D2 may unify them later).
- Styling: one ordinary Body label at `style::TIMER_TIMESTAMP_TEXT_SIZE` (16) — the same visual tier as the From/To rows it sits between. No monospace, no color, no strong text, no tooltip-only information, no second row.
- **Live semantics:** while Running, `counted_cost(timer, now)` recomputes each frame; the existing ~4 Hz RUNNING tick repaints it. Paused freezes it automatically (counted time excludes the current pause); Stopped shows the final frozen total (`elapsed_seconds` is final after Stop). `Ok(None)` is unreachable when a rate exists but is handled as `unavailable`; `Err(_)` (elapsed overflow) renders `Rate: … — Total: unavailable`, mirroring the info window's `Cost: unavailable`.
- The row is display-only: no interaction, no debounce key, no action, no widget info requirement beyond the ordinary label.

### R6 — Info window: verified complete, zero code change

- `info_window_details.rs` already renders, for rated timers only, `Hourly rate: {amount:.2} / hour` and `Cost: {amount:.2}` / `Cost: unavailable`, using `counted_cost` with the same pause/stop semantics.
- Snapshot synchronization (`open`, `refresh_snapshot` after Create/Apply/Save, `close_absent`) already clones the `Timer` including its rate; a newly created rated timer's window shows the rate on open, and a long-open window keeps the rate through lifecycle transitions.
- Task 3 changes no info-window file. The 4.5a verifier must demonstrate (static diff + existing tests) that the display wiring is complete; the only permitted change is the D2 optional symbol unification, decided in 4.1b.

### R7 — Creation rate row control specification

- Row content, left to right: checkbox labelled exactly `Hourly rate`; read-only Body label of the current default money symbol; one `DragValue` bound to `rate_value_mut()`.
- DragValue behavior constants declared in `creation_rate_input.rs` (behavior constants, not style tokens, mirroring Task 1's pattern): `CREATION_RATE_DECIMALS: usize = 2`, `CREATION_RATE_DRAG_SPEED: f64 = 0.25`, plus `.range(0.0..=f64::MAX)` and `.update_while_editing(false)`; `.custom_parser` accepts only text that parses to `f64` **and** passes `HourlyRate::new`, so negative/NaN/infinite/malformed commits are impossible.
- Disabled states via `ui.add_enabled` with default disabled visuals, each behind a **named** helper (single-section boolean rule):
  - `creation_row_enabled(creation_enabled)` — the checkbox: closed when the creation gate is shut (reuse of the gate, R8); independent of `use_rate`.
  - `rate_editor_enabled(creation_enabled, use_rate)` — the DragValue: additionally closed when the checkbox is unchecked. Unchecked leaves the editor visible but greyed (layout-stable), matching the Task 1 disabled-visual pattern.
- The row is rendered only when the mode is enabled (R1); when hidden, the draft is retained, not cleared.
- Dragging/typing/Enter/focus-loss/tab-switch queue nothing; only the `New timer` click produces the action.

### R8 — Debounce: reuse the creation gate; debounce.rs untouched

- The single existing global 300 ms creation gate (`allow_creation`/`mark_creation_used`) drives, exactly as today: the three segment editors, **and now** the rate checkbox and DragValue enabled state, and the `New timer` button. One mark on the accepted click.
- No new gate, no new `DebounceAction`, no sentinel timer id, no periodic repaint for the row. `debounce.rs` is at its 200-line cap and gains **zero lines**; the existing debounce suites must pass unchanged.
- Independence invariants hold automatically: the creation gate is already independent of the five settings gates, per-timer Transition gates, and all modal gates; the rate row introduces no new relationship to test beyond the existing creation-gate suite.

### R9 — `CreationRateDraft` session lifecycle

- Created once in `TempusDeckApp::with_state` from the booted default rate, `use_rate = true`. Shell-owned; never in `AppState`, egui memory, or persistence.
- Reset semantics mirror `InitialTimeDraft` (V44/V45): **only** after a drained create/save/reload full success, `reset(current_default_rate)` restores checked + default amount. Errors preserve the draft exactly.
- Reconcile semantics mirror `SettingsSession`: a successful `HourlyRateDefaults` save calls `reconcile_rate(new_default_amount)` (amount only; `use_rate` untouched) so the next creation pre-fills the freshly saved default. Segment/orientation/exit/mode successes and every failure leave the creation draft untouched.
- Mode toggling never mutates the draft; tab switches retain it; restart re-seeds from boot defaults (drafts are session state by design).

### R10 — Payload: extended `CreateTimer`, copied decision

```text
CreateTimer { initial_segments: OffsetSegments, hourly_rate: Option<f64> }
```

- `hourly_rate` is `draft.resolved_rate()` evaluated at click time: `Some(validated_amount)` or `None`. The value is copied; later dragging cannot mutate a queued action.
- No new variant, no `Result` payload, no error string in the action. The two existing `CreateTimer` test literals are updated mechanically with `hourly_rate: None` (D4).
- The existing creation gate mark (`mark_creation_used`) happens on the accepted click exactly as today, before queueing.

### R11 — Drain: rated creation path and exact outcome handling

- `ActionDrain` gains the `creation_rate_draft` field; `drain_create(creation: TimerCreation)`:
  1. exactly one `now_unix()` read (unchanged clock discipline);
  2. `AppState::create_rated_timer(now, creation)`;
  3. on success, the named helper resets **both** drafts (initial time to 00:00:00, rate decision to checked + current default rate);
  4. on error, no defensive reload changes — the existing `reload_on_error` + `synchronize_info_windows` sequence is preserved verbatim;
  5. return value = `outcome.is_ok()` (repaint matrix unchanged: accepted create ⇒ true, rejected ⇒ false).
- The settings arm (R9 reconcile) is the only other consumer of the new field.
- No other drain arm, clock read, or repaint classification changes. An empty following drain remains false.

### R12 — AppState, domain, and persistence boundaries

- New `AppState::create_rated_timer(&mut self, now: UnixSeconds, creation: TimerCreation)` in the `app_state/creation.rs` child: validate `InitialOffset::from_segments(creation.initial_segments)`, build `TimerStartRequest { name: None, comment: None, timezone: machine_timezone, hourly_rate: creation.hourly_rate, initial_offset }`, `Timer::start`, save, reload — identical to today's path except the rate field.
- Existing `create_timer` keeps its exact two-argument signature and behavior (delegate with `TimerCreation::without_rate`); all existing app-state suites compile without call-site churn.
- Domain change: **zero**. Persistence change: **zero** (the `hourly_rate` column, insert statement, and reader already exist; `currency_symbol` stays `NULL` per D1).
- Settings reads are cached-only (`AppState::settings()`); no per-frame store/backend access is added anywhere.
- The mode/defaults data flow never enters the timer creation path except through the user's per-timer decision; `AppState` never auto-fills the rate from settings.

### R13 — Style tokens, hierarchy, and sizing

- **Zero new `style.rs` tokens.** The row uses existing Body text, the checkbox/button defaults, `TIMER_TIMESTAMP_TEXT_SIZE` for the card row, and default egui widget/item spacing between the initial-time row, the rate row, and the action row (`INITIAL_TIME_ACTION_SPACING` still separates the last creation row from the action row).
- The only new numeric constants are the two behavior constants in `creation_rate_input.rs` (R7) and `MONEY_DECIMAL_PLACES` in `card_rate_row.rs` — all named, none in `style.rs`.
- No new global text style, color, font, theme override, per-control style override, or window auto-resize. Existing card/window-sizing/modal/info-window constants remain frozen; the D3 estimate-drift risk is recorded, not tuned.

### R14 — Responsive layout, accessibility, and keyboard behavior

- The rate row uses `horizontal_wrapped` like its neighbors; narrow widths wrap without custom breakpoints. It stays outside the card `ScrollArea` and scrolls nowhere itself.
- The checkbox's full visible label is its accessible name. The DragValue is associated via `.labelled_by(<checkbox id>)` (the checkbox label names the row's editor); the symbol label is a semantic read-only Body label.
- Standard egui Tab focus, Space/Enter checkbox activation, and drag/typed editing apply; disabled states use default `add_enabled` visuals. No custom key handling, focus traps, tooltips-as-labels, or accessibility-id sentinels.
- The card rate row is a semantic read-only label; it steals no focus and introduces no color-only state, animation, loading state, or network behavior.

### R15 — File limits, module boundaries, and mandated extractions

- Every touched/new `src/` file ≤200 lines; every function/test body ≤50 lines; depth ≤2; ≤2 arguments or param object; members private by default; self-documenting names; named helpers for multi-section conditions; no commented-out code, no magic numbers.
- Line counts at specification time (4.1b must recheck): `app_state.rs` **199**, `debounce.rs` **200** (zero-change constraint), `timer_card.rs` **190**, `tempus_deck_app.rs` **193**, `action_drain.rs` **171**, `tabs.rs` **150**, `card_lists.rs` **105**, `tab_action.rs` **39**.
- Mandated extractions: creation methods → `app_state/creation.rs`; card rate row → `card_rate_row.rs`. `timer_card.rs` may add only the param field + one call (+≈6 lines). `tempus_deck_app.rs` (+≈3 lines) and `action_drain.rs` (+≈8 lines) fit under the cap; if the recheck disproves this, escalate to the planner rather than compressing unrelated code.
- Renderer files contain no `AppState` mutation, repository, file, or clock access; the checkbox/DragValue mutate only the shell-owned draft; only the drain and `AppState` touch persisted state.
- If these boundaries cannot fit, STOP and return to the planner. Do not widen visibility, add a sentinel/gate in `debounce.rs`, alter the schema, or add a domain rate setter.

### R16 — Required egui-free tests

Real in-memory SQLite everywhere; no egui context; each new suite as a `#[path]` child beside its owner; ≤200/50-line caps; fixtures reuse `app_state_test_helpers` / `pause_all_test_helpers::local_state` / `settings_test_helpers::rated_state` where possible.

1. **`creation_rate_draft_tests.rs`** — default seed is checked with the default amount; `resolved_rate` is `None` unchecked, `Some(amount)` checked+valid, `None` checked+invalid; `set_use_rate` flips only the flag; `reconcile_rate` changes only the amount; `reset` restores checked + default after dirty edits.
2. **Domain (existing suites authoritative, no duplication):** `timer_editability_tests`, `timer_transitions`, and the persistence round-trip suites prove set-at-creation, lifecycle immutability, and rehydration. Static verification (4.5a): no rate mutator exists and none was added.
3. **AppState integration (new tests beside `app_state_tests`):** `create_rated_timer_persists_rate_and_reloads` (rate survives save/reload), `create_rated_timer_without_rate_stores_none`, `create_rated_timer_rejects_an_invalid_rate_and_creates_nothing` (`-1.0` payload ⇒ `Err`, no timer, lists intact), and `legacy_create_timer_still_stores_none`.
4. **Drain integration:** `rated_create_reaches_the_domain` (queued amount lands on the rehydrated timer), `create_timer_success_resets_both_drafts` (dirty drafts → success → both reset to seeded values), `create_timer_failure_preserves_both_drafts` (invalid segments; both drafts byte-identical, repaint false), and the existing repaint matrix tests updated mechanically (D4) pass unchanged.
5. **Settings drain:** `defaults_save_success_reconciles_the_creation_rate_draft` (amount follows the saved default; `use_rate` untouched) and `mode_toggle_never_touches_the_creation_draft`; the existing `hourly_mode_toggle_preserves_existing_timer_rates` and `hourly_defaults_success_reconciles_only_defaults_drafts` remain and pass unweakened.
6. **`card_rate_row_tests.rs`** — the pure builder: exact `Rate: ¤ 25.00/h — Total: ¤ 12.50` shape, `unavailable` on `Ok(None)`/`Err(_)`, no-rate input produces no row (early-return contract), and the two-decimal format at the constant.
7. **Regression:** all existing suites (app-state, ordering, backdating, ticking, history, exit, pause-all, repaint, settings, debounce, domain, persistence) pass after the mechanical fixture adaptations; no existing assertion is weakened.

### R17 — Implementation gate, documentation, and scope boundaries

After implementation, call `alpine-vm_vm_status`, then run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required: exit 0 and `ALL CHECKS PASSED` (fmt-check, locked check, all tests, clippy). Host Cargo prohibited. No gate during this 4.1a step; container success is never Windows GUI evidence.

During the later documentation step: `docs/egui-ui-conventions.md` gains the creation-rate row contract, draft lifecycle, payload/drain flow, card row format, and debounce-reuse note; `architecture.md` extends the creation data flow (TabAction → TimerCreation → create_rated_timer → Timer) and the card/info display wiring; `project-structure.md` lists the new modules/tests. No Task 4 work, no TODO edit in this step, no changelog entry, no roadmap/brief change, and no claim of GUI behavior before the operator pass.

## 5. Verification matrix

The 4.5a verifier records PASS/FAIL with file/line or test-log evidence for every row. GUI/runtime claims remain operator evidence.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | Mode off by default; with the mode off, no rate checkbox/DragValue/symbol label renders anywhere and existing screens are pixel-equivalent to pre-Task 3. |
| V2 | R2 | With the mode on, the rate editor pre-fills the current default checked; uncheck and/or edit then create — the queued copy matches the draft at click time. |
| V3 | R3 | Static diff proves no domain/persistence change and no new rate mutator; editability/transition/round-trip suites pass unchanged. |
| V4 | R4 | Unchecked creation stores `NULL`; card and info window render no rate/cost for it while the mode stays enabled; no zero/placeholder row exists. |
| V5 | R5 | Card row position (immediately after `From:`), exact pinned text format, 16-point timestamp tier, live tick while Running, freeze while Paused, final total when Stopped, `unavailable` on error. |
| V6 | R6 | Info-window rate/cost rows render for rated timers only, snapshot sync carries the rate, and zero info-window code changed (except an explicitly planned D2 edit). |
| V7 | R7 | Checkbox label, symbol label, DragValue constants/parser/range, disabled matrix via named helpers, and no-queue-on-edit all match. |
| V8 | R8 | Only the existing creation gate is used; `debounce.rs` diff is empty; no new `DebounceAction`/sentinel; existing debounce suites pass. |
| V9 | R9 | Draft seeded at boot, reset only on create success, reconciled only on defaults-save success, retained across mode toggles/tab switches/failures. |
| V10 | R10 | `CreateTimer` carries exactly the two pinned fields; payload copied at click; only the two mechanical test-literal updates exist. |
| V11 | R11 | Drain calls `create_rated_timer` once per create with one clock read; both-drafts reset on success; failure path and repaint matrix unchanged; empty following drain false. |
| V12 | R12 | `TimerCreation`/`create_rated_timer` match the pinned shape; `create_timer` unchanged for callers; no domain/persistence diff; settings reads cached-only. |
| V13 | R13 | `style.rs` diff is empty; only the three named behavior/format constants exist; no frozen metric changes and no new text style/color. |
| V14 | R14 | `horizontal_wrapped` row outside scroll containers, `labelled_by` association, standard keyboard behavior, default disabled visuals. |
| V15 | R15 | All caps met with the two mandated extractions; 4.1b rechecked counts; no visibility widening or unrelated compression. |
| V16 | R16 | All listed new suites exist, are egui-free, use in-memory SQLite, and pass; no existing assertion weakened. |
| V17 | R17 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V18 | R17 | OP-T3-1..5 carried with honest PENDING/results; diff contains no Task 4 work, no TODO/changelog/roadmap change, and no per-timer rate editing surface. |

## 6. Operator checklist additions

All items are **PENDING** by definition and require a real Windows operator pass with the Task 3 executable. Container success cannot mark any item passed.

### OP-T3-1 — Mode off: nothing appears, nothing stored

Fresh settings (mode off): Running shows exactly the pre-Task 3 creation block (initial time + `New timer` + `Pause all`), no rate controls. Create several timers: no card shows a rate/total row; info windows show no rate/cost rows. Restart: still nothing, and the DB rows contain no rate values. Toggle the mode on and off again: previously created timers remain rate-less with no display change.

### OP-T3-2 — Mode on: pre-fill, uncheck, modify, immutability

Enable the mode with defaults `¤`/`0.0` (then save a non-zero default, e.g. 25). The creation row appears with `Hourly rate` checked, the `¤` symbol, and 25.00 pre-filled. (a) Uncheck and create → the timer shows no rate/total anywhere, even though the mode stays on. (b) Check, drag the rate to e.g. 40, create → the card shows `Rate: ¤ 40.00/h` with a ticking total; the info window shows the rate/cost rows. Restart: the created rates are unchanged, no post-start rate editor exists anywhere (card, info window, Settings), and modifying defaults afterwards does not alter any timer's stored rate.

### OP-T3-3 — Live total, pause freeze, stop final, mode-off preservation

With a rated Running timer, watch the total tick (~4 Hz) and match a hand calculation at a known elapsed time. Pause: the total freezes at the counted value; Resume: it resumes from there. Stop: the total is the final frozen amount and stays constant on the History card; the info window matches. Disable the mode afterwards: rated timers (running and historical) still show rate/total on cards and in info windows; restart preserves everything; rate-less timers still show nothing.

### OP-T3-4 — Debounce, keyboard, and invalid input

Keyboard-only: Tab reaches `Hourly rate`, toggle with Space/Enter; the DragValue is reachable and disabled while unchecked and during the creation debounce window. Rapid double-click `New timer`: exactly one timer is created per accepted click (rate and segments both debounced). Type an invalid rate (negative/malformed): it cannot be committed, and creating with an unchecked/unchanged draft behaves per OP-T3-1/2. Confirm the rate controls don't block or get blocked by unrelated per-timer buttons or Settings gates.

### OP-T3-5 — Regression and scope guard

Recheck ordinary create/backdating, Pause/Resume/Stop, Pause all, ticking, stable ordering, History Remove/Restore, info-window name/comment editing, crash recovery, all exit options, and geometry. Confirm orientation switching keeps rate rows correct in both layouts. Confirm there is still no way to change a timer's rate after start, no new DB column/schema change (`currency_symbol` remains `NULL` unless D1 explicitly planned otherwise), and no Task 4 deliverables were pulled forward. Record any regression without patching during validation.

## 7. 4.1b traceability and completion criteria

The Task 3 4.1b plan must: pin D1–D4 (symbol source, info-window unification, estimate treatment, fixture strategy) with exact tests and operator steps; recheck all cited line counts before coding; translate R7/R10/R11 into exact signatures and test names. Task 3 front-end verification (4.5a) must report R1–R17 and V1–V18 individually, cite source/test evidence, and carry OP-T3-1..5 as PENDING until real Windows evidence exists.

Implementation is specification-complete only when:

1. With the mode off, the app is behaviorally identical to pre-Task 3; with the mode on, the creation row pre-fills the checked default and the decision resolves at click time only.
2. The rate is set exclusively through `Timer::start`, is immutable by construction (no mutator added), and unchecked timers store/display nothing anywhere.
3. Rated cards show the pinned rate/total row with live/paused/stopped semantics, and the info-window wiring is verified complete.
4. Mode toggles and defaults saves never alter stored rates, and the creation draft's seed/reconcile/reset lifecycle matches the pinned semantics.
5. All required egui-free tests pass, both mandated extractions land within caps, the container gate is green, and every operator item remains honestly PENDING until executed.
