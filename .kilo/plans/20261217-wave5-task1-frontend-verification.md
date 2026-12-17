# Wave 5 Task 1 — 4.5a Front-end Implementation Verification

- **Date:** 2026-12-17
- **Scope:** TODO Task 1 only — Settings tab UI and its supporting settings persistence. Tasks 2, 3, and 4 were not reviewed or implemented.
- **Normative authority:** `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md` (R1–R24, V1–V32, OP-T1-1..10), with D1–D4 resolved by `.kilo/plans/20261217-wave5-task1-settings-tab-implementation.md`.
- **Reviewed branch/version:** `feat/wave5-settings-hourly-rate`, Cargo package `0.4.0`.
- **Reviewed implementation:** `23d1b15`, `2c7378d`, `c6a0ce9`, `cf95dd3`, `b829444`; documentation commit `127010d`. Read-only inspection used `git diff main..HEAD`, `git show`, current source/tests/docs, and the existing gate log.
- **Verification boundary:** no `src/` edits, no TODO edits, no commits, no host Cargo, and no new gate/runtime run. The cited gate is the pre-existing final container log. Windows GUI, keyboard, native filesystem, and dual-persistence runtime behavior remain operator evidence only.

## 1. Result summary

- **R1–R24:** **19 compliant, 5 deviations** — deviations are **R17, R18, R21, R22, R24**.
- **V1–V32:** **26 PASS, 6 FAIL** — failures are **V22, V23, V26, V27, V28, V30**.
- The control inventory/order, HH/SS invariant, value-only orientation, four-option exit selector, hourly-mode UI, About line, D1–D4 persistence mechanism, boot order, drain/repaint wiring, five gates, and Task 2/3 boundaries match the specification statically.
- The deviations do **not** establish a Windows runtime failure. R17 is a per-frame allocation-budget violation; R18/R21 are incomplete required test assertions; R22 is a quality-rule violation; R24 is documentation drift.
- **Container evidence:** `logs/checks/dev-checks-20261217T171617Z.log:677,691-694` records **356 passed, 0 failed**, each check at exit 0, and `ALL CHECKS PASSED`. This is not GUI or Windows filesystem evidence.
- **OP-T1-1..10:** all **PENDING** in §6. Task 1 is not specification-complete until the deviations are resolved and the operator pass is recorded independently.

## 2. Per-requirement compliance (R1–R24)

| ID | Result | Evidence / deviation |
|---|---|---|
| **R1** | **Compliant** | `src/app/settings_tab.rs:22-35` has one vertical `ScrollArea` and the fixed Time display → Layout → Exit behavior → Hourly rate → optional error → About order. `:46-90` contains only the pinned labels/About content. `src/app/tabs.rs:55-73,166-174` keeps the selector outside and removes the placeholder. Choice rows use `horizontal_wrapped` at `settings_choice_controls.rs:23,76,106`. |
| **R2** | **Compliant** | UI predicates are `settings_choice_controls.rs:44-50`; domain revalidation occurs at `:52-63`; copied updates queue at `:66-72`. The exact matrix/restoration test is `settings_choice_controls_tests.rs:8-33`. `src/time/segment_visibility.rs:16-24` rejects both-hidden, and `src/settings/settings_codec.rs:34-40` accepts only the three canonical states. `src/app/tabs.rs:129-139` supplies cached visibility to the shared Running/History card renderer; `timer_card.rs:90-94` calls `format_hhmmss` and preserves `--:--:--`. Existing shapes are tested in `src/time/hhmmss.rs:57-79`. |
| **R3** | **Compliant** | `settings_choice_controls.rs:74-102` maps Vertical/Horizontal, ignores already-selected clicks, and uses only the orientation gate/update. `src/app/window_sizing.rs:10-11` aliases `LayoutOrientation` as `WindowOrientation`. `tempus_deck_app.rs:71` keeps shell orientation `Vertical`; the only fit call is the pre-existing launch fallback in `tempus_deck_app/window.rs:15-25`. No settings-driven viewport/layout application was added. |
| **R4** | **Compliant** | Exact labels/order/map are `settings_choice_controls.rs:104-134`; default and strict codecs are `src/settings/exit_behavior.rs:5-33`. `src/app/action_drain/settings.rs:21-32` refreshes the shell copy on success and leaves it unchanged on failure. `action_drain/settings_tests.rs:121-157` covers both outcomes. The 4×2 close matrix remains in `src/app/exit_behavior.rs:16-28` and `exit_behavior_tests.rs:15-29`; no close-flow child changed in `main..HEAD`. |
| **R5** | **Compliant** | `src/app/settings_hourly_rate.rs:23-45` handles the mode update; `:47-78` conditionally renders labelled symbol/rate editors with the pinned decimals, speed, range, update policy, and parser; `:80-96` implements valid-and-dirty gated explicit Save. `src/settings/hourly_rate_defaults.rs:19-29,49-50` trims/validates symbol and rate. Drafts/reconciliation are in `settings_session.rs:6-59` and `action_drain/settings.rs:21-32`. `AppState::create_timer` still sets `hourly_rate: None` at `app_state.rs:120-136`; no Task 3 behavior was introduced. |
| **R6** | **Compliant** | `src/app/settings_tab.rs:82-85` has exactly `format!("TempusDeck v{}", env!("CARGO_PKG_VERSION"))` and the required non-wrapping read-only `Label`. `Cargo.toml:3` supplies `0.4.0`. A source-wide search found exactly one `CARGO_PKG_VERSION` occurrence and no hard-coded About version. |
| **R7** | **Compliant** | `git diff main..HEAD -- src/app/style.rs` adds only `SETTINGS_SECTION_SPACING: f32 = 12.0` at `style.rs:71-73`. Section labels use strong default Body at `settings_tab.rs:89-90`; the error uses only `error_fg_color` at `:72-79`. Hourly behavior constants remain local at `settings_hourly_rate.rs:12-13`. Frozen metrics and auto-resize behavior are unchanged. |
| **R8** | **Compliant** | Selector/scrolling and wrapping are evidenced in R1. Full visible labels are used by standard Checkbox/Radio/Button widgets. Both editors associate their visible labels through `ui.add(editor).labelled_by(label.id)` at `settings_hourly_rate.rs:59-77`. Disabled controls use `add_enabled`; the error is an inline label with no focus request or custom key handling (`settings_tab.rs:72-79`). Actual keyboard/accessibility behavior remains OP-T1-3/9 PENDING. |
| **R9** | **Compliant** | `SettingsSession` owns only drafts/error (`settings_session.rs:6-59`) and is initialized once from cached defaults at `tempus_deck_app.rs:62-76`. Every accepted renderer path marks its gate, clears error, then queues; drain success clears/reconciles only defaults and failure only records `error.to_string()` (`action_drain/settings.rs:11-32`). No failure reload/retry or unrelated draft reset exists. Required test assertions are nevertheless incomplete under R18/R21 below. |
| **R10** | **Compliant** | Only `UpdateSettings { update }` was added at `src/app/tab_action.rs:34-38`; the complete five-variant payload is `src/settings/app_settings.rs:83-91`. `action_drain.rs:36-54` drains in queue order without short-circuiting. `action_drain/settings.rs:11-32` performs one AppState update, returns true for both outcomes, refreshes exit copy on success, reconciles only defaults, and records failure without clock/timer operations. Empty drain remains false. |
| **R11** | **Compliant** | Exact resolved defaults are `src/settings/app_settings.rs:26-35` and `hourly_rate_defaults.rs:6-7,40-46`. The six logical keys are `settings_codec.rs:10-15`, with strict segment/mode/rate/symbol codecs at `:20-73` and canonical complete snapshots at `:75-104`. `window.geometry` remains separately wired through `WindowGeometryStore` in `src/main.rs:67-78`. No default write precedes resolution. |
| **R12** | **Compliant** | `AppSettingsStore::boot` performs one portable read and six DB gets with no writes (`app_settings_store.rs:55-70,116-125`). `settings()` is a memory accessor at `:72-75`. `update` clones, applies granularly, writes file then six DB rows, and commits cache only after all succeed (`:77-87,127-137`). No settings save exists in `on_exit`, `Drop`, timer creation, checkpointing, or frame accessors. |
| **R13** | **Compliant** | Implementation plan §2 (`:49-158`) explicitly pins D1–D4: `tempusdeck-settings.txt`, versioned UTF-8 key/value; exe → APPDATA/TempusDeck → `./` resolution; valid file field > DB > default with zero boot writes; file first, then DB, cache after both, no false atomicity claim. `Cargo.toml`/`Cargo.lock` diffs contain only the Step-3 `0.3.0` → `0.4.0` package-version synchronization, not a dependency change. |
| **R14** | **Compliant** | `src/main.rs:61-91` boots geometry → independent app-settings repository/path/store → checkpoint → timezone → AppState before `run_native`; `current_exe_directory` is `:94-100`. `app_state_sources.rs:11-18` carries one `settings_store`. `tempus_deck_app.rs:59-80` retains the two-argument constructor, initializes session from cached defaults, and stays Vertical. `boot_error.rs:11-56` adds typed `Settings` propagation. No lazy load was added. |
| **R15** | **Compliant** | `src/settings/` has no egui/eframe/`crate::app` import and owns no timer repository. `AppState` privately owns the unified store (`app_state.rs:36-48`); the shell owns only session/copy. `SegmentVisibility` and `HourlyRate` stayed in their original modules. `TabAction`, settings gates, and settings drain use the mandated extractions. Choice/hourly renderers have no repository/file/clock access; shared fixtures use independent in-memory SQLite and unique `target/settings-tests/` paths (`app_state_test_helpers.rs:14-17,31-61`). |
| **R16** | **Compliant** | `src/app/debounce/settings.rs:8-25` defines exactly five private optional-`Instant` fields under `SettingsGates`, initialized to None in both parent constructors (`debounce.rs:56-88`). Ten allow/mark methods reuse the shared 300 ms gate (`debounce/settings.rs:28-77`). No sentinel or new `DebounceAction` exists. Renderer order is allow → `add_enabled` → validation → mark → clear → queue. Editors mark nothing; only Save is gated. |
| **R17** | **DEVIATION** | Repaint/clock/I/O wiring is correct: both settings outcomes return true (`action_drain/settings.rs:11-18`), a following empty drain is false, and only the two existing shell repaint sites remain (`tempus_deck_app.rs:155-169`). However, every hourly-enabled Settings frame clones the symbol draft at `settings_hourly_rate.rs:61` and constructs an owned `HourlyRateDefaults` through `defaults_candidate()` at `:80-86`; that candidate allocates a new trimmed `String` via `settings_session.rs:38-40` and `hourly_rate_defaults.rs:19-28`. R17 explicitly permits hourly draft cloning **only on accepted Save**, so **V22 fails**. |
| **R18** | **DEVIATION** | Default, strict codec, hourly validation, segment matrix, and granular-update suites exist and pass: `app_settings_tests.rs`, `layout_orientation_tests.rs`, `exit_behavior_tests.rs`, `hourly_rate_defaults_tests.rs`, `settings_codec_tests.rs`, and `settings_choice_controls_tests.rs`. Existing domain/time files are absent from `main..HEAD`. But R18.6 is incomplete: `settings_session_tests.rs:13-27` does not prove changed drafts differ from cached defaults, and `:52-61` only calls `clear_error`; no session/drain test proves dirty-draft retention across mode off/on and a failed save. The dirty/invalid Save predicate also has no direct changed-value coverage. Therefore **V23 fails** despite the green test log. |
| **R19** | **Compliant** | `app_settings_store_tests.rs:47-179` covers empty zero-write boot, every update in both backends plus reconstruction, cache isolation, valid file conflict, partial/missing sources, wholesale malformed-file fallback, and invalid-file-value DB fallback. `app_settings_store_failure_tests.rs:26-103` covers fatal DB reads, portable/DB write failures, file-first convergence, next-success recovery, and duplicate/unknown keys. `portable_settings_tests.rs:24-129` covers D1/D2 cases and real-file replacement. Tests use in-memory SQLite and unique gitignored directories via `src/settings/test_helpers.rs:7-25`. |
| **R20** | **Compliant** | `src/app/debounce/settings_tests.rs` contains four passing egui-free suites: exact 299/300 boundaries for all five (`:76-89`), mutual independence (`:91-104`), bidirectional independence from all 12 existing global/timer-keyed marks including crash Pause-all and exit Close/Cancel (`:44-74,106-122`), and per-timer transition independence (`:124-136`). Frozen debounce files were not enlarged. |
| **R21** | **DEVIATION** | Six drain tests exist and pass in `action_drain/settings_tests.rs` and `settings_rate_tests.rs`, and the 356-test regression gate is green. Required assertions are incomplete: (1) `settings_failure_records_error_and_requires_followup` checks only `starts_with` at `settings_tests.rs:181-182`, not exact `SettingsError::to_string()`, and never seeds/asserts dirty drafts before failure (`:160-186`); (2) defaults tests prove success/unrelated mode retention but not failure retention (`settings_rate_tests.rs:14-43`); (3) `rate_snapshot` captures only id/state/rate/`EventKind` (`settings_tests.rs:77-91`), so the mode-preservation test at `settings_rate_tests.rs:45-76` does not compare created/started/stopped timestamps or complete `TimerEvent` values/timestamps as R21.5 requires. **V26 and V27 fail.** |
| **R22** | **DEVIATION** | Read files remain within the 200-line cap, including the near-cap `app_state.rs` 199, `debounce.rs` 200, `action_drain.rs` 196, and `app_settings_store.rs` 198; reviewed new functions/tests remain within 50 lines and the mandated extractions are present. Two new helpers nevertheless violate the maximum-two-argument rule: `write_temp_and_rename(temp, target, settings)` at `src/settings/portable_settings.rs:89-96` and `field_differs(before, after, index)` at `src/settings/app_settings_tests.rs:24-33`. Therefore **V28 fails**. |
| **R23** | **Compliant** | Existing final log `logs/checks/dev-checks-20261217T171617Z.log`: fmt `:2`, check `:285`, 356-test result `:677` and test PASS `:691`, clippy PASS `:693`, `ALL CHECKS PASSED` `:694`. The verifier did not run any gate or host Cargo command. This satisfies V29 only as container evidence. |
| **R24** | **DEVIATION** | Required conventions/architecture/structure updates exist and explicitly leave OP-T1-1..10 pending. Three accuracy defects remain: `architecture.md:22` still says `src/lib.rs` exposes only app/domain/persistence/time, omitting settings; `architecture.md:349-357` describes the immediate repaint as limited to Create/Apply/History and omits settings success/failure even though item 9 documents it; `.agent/project-structure.md:79` claims the rate test preserves timestamps/full event lists while its snapshot omits them (R21 above). **V30 fails**. No changelog/roadmap/Task 2/3 implementation claim was added. |

## 3. Verification matrix (V1–V32)

| ID | Result | Evidence |
|---|---|---|
| **V1** | **PASS** | One vertical scroll and exact section/control order: `settings_tab.rs:22-35,46-90`; selector outside: `tabs.rs:55-73`; no placeholder/extra control found. |
| **V2** | **PASS** | About is emitted unconditionally after optional error at `settings_tab.rs:30-34,72-85`; no editor/link/second About line. Scrolled/visual states remain OP-T1-1 PENDING. |
| **V3** | **PASS** | Exact matrix plus restoration: `settings_choice_controls_tests.rs::segment_toggle_enabled_matrix_never_allows_both_hidden`; rendering uses checked cached values and `add_enabled` at `settings_choice_controls.rs:21-50`. |
| **V4** | **PASS** | Both-hidden rejection: `segment_visibility.rs:16-24`, `settings_codec_tests.rs::segment_codec_round_trips_every_valid_state_and_rejects_both_hidden`; card flow: `tabs.rs:129-139`, `timer_card.rs:90-94`; three shapes: `time/hhmmss.rs` tests. |
| **V5** | **PASS** | Radios/update only: `settings_choice_controls.rs:74-102`; store round trip: `app_settings_store_tests.rs::every_granular_update_round_trips_and_writes_both_backends`; shell stays Vertical at `tempus_deck_app.rs:71`; sizing alias `window_sizing.rs:11`. |
| **V6** | **PASS** | Labels/default/codecs: `settings_choice_controls.rs:109-124`, `settings/exit_behavior.rs:5-33`; 4×2 matrix test; success/failure copy synchronization: `action_drain/settings_tests.rs::exit_behavior_success_refreshes_shell_copy_and_failure_preserves_it`. |
| **V7** | **PASS** | Mode/editors/Save: `settings_hourly_rate.rs:23-96`; validation: `hourly_rate_defaults.rs` and its eight tests; session ownership: `settings_session.rs`; no Task 3 creation/edit/card behavior in the diff. Runtime widget validation remains OP-T1-6 PENDING. |
| **V8** | **PASS** | Exact expression/non-wrap label: `settings_tab.rs:82-85`; `Cargo.toml:3` is `0.4.0`; sole source occurrence confirmed by search. |
| **V9** | **PASS** | Style diff adds only `SETTINGS_SECTION_SPACING = 12.0`; strong Body labels and default controls/theme at `settings_tab.rs:89-90` and choice/hourly renderers; no frozen metric diff. |
| **V10** | **PASS** | Static scrolling/wrapping/full labels/default disabled visuals: R1/R2 evidence; `labelled_by` on both editors at `settings_hourly_rate.rs:63,76`; inline non-focus error at `settings_tab.rs:72-79`. Keyboard/accessibility delivery is not claimed; OP-T1-3/9 PENDING. |
| **V11** | **PASS** | Production lifecycle is correct by construction: shell-owned session (`tempus_deck_app.rs:52,62-76`), no mode/tab ownership change, defaults-only reconcile and failure-only error write (`action_drain/settings.rs:21-32`). Missing test assertions are separately failed at V23/V26, not treated as proof of a production draft reset. |
| **V12** | **PASS** | Sole new TabAction at `tab_action.rs:34-38`; five granular variants at `app_settings.rs:85-90`; choice/hourly renderers only queue copied values and do not touch stores/files. |
| **V13** | **PASS** | Queue-order loop `action_drain.rs:36-54`; single AppState delegation `app_state/settings.rs:15-18`; settings handler has no clock/timer/reload/sync call (`action_drain/settings.rs:11-32`); existing arms/classifications unchanged in diff. |
| **V14** | **PASS** | Exact defaults/keys: `app_settings.rs:26-35`, `settings_codec.rs:10-15`; strict tests in four codec/value suites; geometry remains a separate store at `main.rs:67-70`; zero boot writes test exists. |
| **V15** | **PASS** | Complete snapshot shared by both backends: `settings_codec.rs:75-104`; file→DB→cache: `app_settings_store.rs:79-86`; both-backend round trips and failure/convergence tests in `app_settings_store_tests.rs` / `app_settings_store_failure_tests.rs`. |
| **V16** | **PASS** | D1–D4 are explicit in implementation plan §2; implementation matches them; Cargo diffs show no dependency addition. OP-T1-7/8 below use the selected mechanism, not a recommendation. |
| **V17** | **PASS** | Exact boot slot and ownership: `main.rs:61-91`; standalone `ExitBehaviorStore` has zero source references; two-argument `with_state` at `tempus_deck_app.rs:59`; no lazy settings read path. |
| **V18** | **PASS** | Settings is egui-free; private AppState store and shell session; shared ExitBehavior/orientation types; mandatory `tab_action`, `debounce/settings`, `action_drain/settings` boundaries; no renderer repository/file access found. |
| **V19** | **PASS** | Five `Option<Instant>` fields and ten methods: `debounce/settings.rs:8-77`; parent constructors initialize None; exit-setting and exit-modal fields are distinct in `debounce.rs:44-46`; no new `DebounceAction`. |
| **V20** | **PASS** | All four settings gate tests pass in the final log at `dev-checks-20261217T171617Z.log:409-412`; coverage includes 299/300, both directions, all 12 prior marks, and per-timer transitions. |
| **V21** | **PASS** | Settings success/failure true at `action_drain/settings.rs:11-18`; following empty false asserted in `settings_tests.rs:117,186`; only two repaint calls remain at `tempus_deck_app.rs:159-168` in the original order. |
| **V22** | **FAIL** | Per-frame hourly allocations violate the accepted-Save-only budget: `settings_hourly_rate.rs:61,80-86` plus allocating `settings_session.rs:38-40` / `hourly_rate_defaults.rs:19-28`. No per-frame DB/file read or settings clock read was found; the deviation is specifically hourly draft cloning/allocation. |
| **V23** | **FAIL** | Value/codec/invariant suites pass, but R18.6 evidence is incomplete: no changed-dirty comparison and no explicit mode off/on + failure dirty-draft retention in `settings_session_tests.rs` or drain tests. Domain/time suites remain unchanged and green. |
| **V24** | **PASS** | Store/portable tests use real in-memory SQLite and unique target directories; both-backend round trips, cache isolation, D1–D4 source/failure/recovery cases are listed in R19 and pass in the final log. |
| **V25** | **PASS** | `debounce/settings_tests.rs` is 136 lines with small helpers/tests and covers every required boundary/independence relationship; final gate green. |
| **V26** | **FAIL** | Success, queue granularity, exit copy, defaults-only success reconciliation, and no-self-loop tests exist. Failure evidence is incomplete: prefix-only error assertion (`settings_tests.rs:181-182`) and no dirty-draft preservation assertions on failure (`:160-186`; `settings_rate_tests.rs:14-43`). |
| **V27** | **FAIL** | Production settings updates have no timer mutation and no Task 2/3 code was found. However, required test proof is incomplete: `rate_snapshot` (`settings_tests.rs:77-91`) omits created/started/stopped timestamps and `TimerEvent::at` values, comparing only id/state/rate/event kinds. |
| **V28** | **FAIL** | File/function caps and mandated extractions are satisfied in reviewed files, but two three-argument helpers violate the argument cap: `portable_settings.rs:89-96` and `app_settings_tests.rs:24-33`. |
| **V29** | **PASS** | Final container log: 356 passed/0 failed (`:677`), test exit 0 (`:691`), clippy exit 0 (`:693`), `ALL CHECKS PASSED` (`:694`). No host Cargo/new gate was used by this verifier. |
| **V30** | **FAIL** | Required docs exist and OP items remain pending, but `architecture.md:22` omits settings from the lib export list, `architecture.md:349-357` omits settings from immediate repaint classification, and `project-structure.md:79` overstates rate-test timestamp/event coverage. |
| **V31** | **PASS** | `git diff --name-status main..HEAD` shows only Task 1 source/tests/docs plus the pre-Task-1 Step-3 version bump and lock synchronization. Shell orientation remains Vertical; `create_timer` keeps `hourly_rate: None`; no schema, changelog, roadmap, or consolidated Task 4 change appears. Test-helper/visibility simplifications are Task 1 scoped and planned. |
| **V32** | **PASS** | §6 carries OP-T1-1..10 explicitly as PENDING. Container results are cited only for V20/V23–V26/V29-style test evidence and are never used as Windows runtime proof. |

## 4. Required test-list coverage assessment

| Spec suite | Present and green | Assessment |
|---|---|---|
| Defaults/granular values | `app_settings_tests.rs`: `default_settings_are_exact`, `settings_update_application_is_granular`, `cloned_snapshot_is_independent` | Complete. |
| Segment/orientation/exit/hourly/scalar codecs | `settings_codec_tests.rs`, `layout_orientation_tests.rs`, `settings/exit_behavior_tests.rs`, `hourly_rate_defaults_tests.rs` | Complete for R18.1–R18.4; existing domain/time suites unchanged. |
| HH/SS UI matrix | `settings_choice_controls_tests.rs::segment_toggle_enabled_matrix_never_allows_both_hidden` | Complete for R18.5. |
| Session semantics | `settings_session_tests.rs` (6) plus drain defaults tests | **Incomplete for R18.6:** actual dirty-vs-clean comparison and explicit hide/show + failure retention are missing. |
| Portable/path/store/failures | `portable_settings_tests.rs` (10), `app_settings_store_tests.rs` (7), `app_settings_store_failure_tests.rs` (5) | Covers the planned D1–D4 cases with real in-memory SQLite and local files. |
| Settings debounce | `debounce/settings_tests.rs` (4) | Complete for R20. |
| Drain integration | `action_drain/settings_tests.rs` (3), `settings_rate_tests.rs` (3) | **Incomplete for R21.3–R21.5:** exact failure text/drafts and full timer timestamps/events are not asserted. |
| Existing regressions | 356 total tests in final container log | All present tests pass; no existing assertion weakening was found in the inspected diffs. Test presence/pass does not fill the explicit assertion gaps above. |

## 5. Front-end quality issues and concrete fix steps

### FE-1 — R17/V22: hourly drafts allocate on ordinary enabled frames

**Evidence:** `settings_hourly_rate.rs:61` clones the symbol every render; `save_defaults_enabled` calls allocating `defaults_candidate()` every render at `:80-86`; `HourlyRateDefaults::new` allocates its canonical symbol.

**Fix steps:**

1. Add a crate-private, non-allocating borrowed-symbol validation/canonicalization helper in `hourly_rate_defaults.rs` and reuse it from `HourlyRateDefaults::new`, keeping validation single-sourced.
2. Add a non-allocating `SettingsSession` predicate for **valid and different from cached** using the borrowed trimmed symbol, `HourlyRate::new(rate_draft)`, and direct symbol/amount comparison. Use it in `save_defaults_enabled`; keep owned `defaults_candidate()` creation on accepted Save only.
3. Render the symbol `TextEdit` through a mutable session draft borrow (for example, a crate-private `symbol_draft_mut`) instead of `to_string()` + setter each frame. Preserve click-time owned payload copying.
4. Extend egui-free session tests for clean canonical equality, trim-equivalent equality, changed symbol/rate dirtiness, and invalid blank/control/negative/NaN cases.
5. In the later implementation/fix cycle, rerun the exact container gate; no gate is run by this verification step.

### FE-2 — R18/R21/V23/V26: failure and draft-retention assertions are incomplete

**Evidence:** failure test checks only an error prefix and does not seed dirty drafts; unrelated/hide-show retention is not fully exercised; changed dirty comparison is absent.

**Fix steps:**

1. In `settings_failure_records_error_and_requires_followup`, seed noncanonical dirty symbol/rate drafts before draining and assert both raw values are byte-for-byte unchanged after failure.
2. Produce the expected failure text by performing the same query-only DB write in the fixture, wrapping its `StorageError` in `SettingsError::DatabaseWrite`, and calling `to_string()`; assert exact equality with `session.error()` rather than `starts_with`.
3. Extend the mode-toggle/defaults tests to drain enable then disable with dirty drafts and assert retention after each unrelated outcome, including failure. Keep defaults-success canonical reconciliation assertions intact.
4. Add explicit clean/trim-equivalent/dirty session comparisons as described in FE-1. Do not weaken existing assertions or claim renderer pixel/click evidence.

### FE-3 — R21/V27: rated-timer snapshot omits timestamps and complete events

**Evidence:** `rate_snapshot` stores `(id, state, rate, Vec<EventKind>)`; it cannot detect timestamp/event-time mutation.

**Fix steps:**

1. Strengthen the test-only snapshot to include `created_at`, `started_at`, `stopped_at`, and `timer.events().to_vec()` (including every `TimerEvent::at`), or compare a test-only full `Timer` clone, which derives `PartialEq`.
2. Keep the pre-seeded rated RUNNING and STOPPED fixtures and compare the complete snapshots after both mode enable and disable.
3. Leave production timer creation and settings drain unchanged; the current static path already performs no timer operation. After the test is strengthened, the existing `.agent/project-structure.md:79` description becomes accurate without weakening the spec.

### FE-4 — R22/V28: two helpers exceed the argument cap

**Fix steps:**

1. Inline the two write/rename statements into the existing two-argument `write_portable_snapshot`, or introduce a small parameter object if extraction remains necessary; remove the three-argument `write_temp_and_rename` signature.
2. Replace `field_differs(before, after, index)` with a two-argument `changed_field_indices(before, after)` helper and compare its returned indices in `settings_update_application_is_granular`, or use a defined parameter object.
3. Recheck all touched files for 200/50-line, depth, and argument limits in the later fix cycle.

### FE-5 — R24/V30: documentation drift

**Fix steps:**

1. Add `settings` to the `src/lib.rs` export list in `.agent/project-info/architecture.md:22`.
2. Amend Data Flow item 5 (`architecture.md:349-357`) so the immediate post-drain classification includes settings `UpdateSettings` success and failure, followed by the unchanged empty-drain/no-busy-loop rule.
3. Complete FE-3 so `.agent/project-structure.md:79` accurately describes timestamps and complete event-list coverage. Do not solve the mismatch by deleting the required coverage claim.
4. Keep OP-T1-1..10 PENDING and make no Task 2/3 implementation claim.

## 6. Operator Windows checklist — ALL PENDING

**Status rule:** no item below has runtime evidence. The 356-test container gate cannot mark any item passed. Use a Windows Task 1 executable reporting `TempusDeck v0.4.0`; record build identifier, date, actual paths, observed text/files/DB rows, and result. Back up the operator SQLite DB and portable file before conflict/failure trials. Do not patch during validation.

**Pinned persistence facts for OP-T1-7/8:**

- Portable file: `tempusdeck-settings.txt`, UTF-8, first line exactly `version=1`, then six logical keys in canonical order. LF and CRLF reads are accepted; writes are LF. Split at first `=`; last duplicate wins; unknown/malformed lines do not contribute valid settings; complete snapshot replacement uses `tempusdeck-settings.txt.tmp` + rename.
- Path: `<running exe directory>\tempusdeck-settings.txt` first. Only if the exe path/parent is unavailable, use `%APPDATA%\TempusDeck\tempusdeck-settings.txt`; if APPDATA is also unavailable/blank, use `./tempusdeck-settings.txt`. An **unwritable** primary directory is a save error, **not** a write-time fallback.
- Read resolution is per field: valid file value > valid SQLite row > default. Invalid file values fall back to that field's DB row; bad/missing `version=1` rejects the whole file. Boot performs **zero writes and no canonical repair/materialization**.
- Every accepted save writes the complete file first, then all six SQLite rows; cache/exit copy commit only after both succeed. There is no cross-backend transaction, rollback, automatic retry loop, or claimed atomicity. After DB failure, the newer file wins restart and the next successful save rewrites both.

### OP-T1-1 — Fixed layout, scrolling, and About — **PENDING**

- [ ] With hourly mode off, confirm Time display → Layout → Exit behavior → Hourly rate → About, no duplicate Settings heading/placeholder, and no symbol/rate/Save controls.
- [ ] Enable hourly mode; confirm symbol editor → rate editor → Save appear in that order before About.
- [ ] Shrink vertically/horizontally; selector remains reachable, choice rows wrap, all sections including About scroll, and no native auto-resize occurs.
- [ ] Confirm exactly one read-only `TempusDeck v0.4.0` line with no editor/link/button/second line.
- **Evidence:** not collected.

### OP-T1-2 — Segment matrix and Running/History formatting — **PENDING**

- [ ] With Running and stopped History timers present, hide HH from both-visible: elapsed becomes `MM:SS`, HH unchecked/enabled, SS checked/disabled.
- [ ] Restore HH, hide SS: elapsed becomes `HH:MM`, HH checked/disabled, SS unchecked/enabled.
- [ ] Restore both and confirm `HH:MM:SS`, including a timer over one hour and uncapped hours.
- [ ] Confirm Running initial-time editors remain HH/MM/SS; no both-hidden/MM-only state is reachable.
- **Evidence:** not collected.

### OP-T1-3 — Segment keyboard, debounce, and restart persistence — **PENDING**

- [ ] Tab to HH/SS and toggle with Enter and Space in separate trials.
- [ ] Confirm the sole visible checked checkbox cannot be deactivated by mouse/keyboard while the hidden one remains available.
- [ ] Rapidly alternate valid changes; only gate-accepted changes save and no both-hidden transient appears.
- [ ] Close/reopen after each valid visibility choice; Settings controls and Running/History formats restore the saved value.
- **Evidence:** not collected.

### OP-T1-4 — Orientation durable but intentionally not applied — **PENDING**

- [ ] Select `Horizontal list`; accepted radio survives restart while Running, History, Settings, scroll directions, window size/minima, and card arrangement remain vertical.
- [ ] Repeat with `Vertical list`; fresh sources default to Vertical.
- [ ] Rapidly click both radios; the orientation gate limits accepted duplicates without blocking unrelated settings controls.
- **Evidence:** not collected.

### OP-T1-5 — Exit selector persistence and immediate cached behavior — **PENDING**

- [ ] Select/restart with each of Close directly, Notify before close, Pause all running timers, Stop all running timers; verify radio and stored value restore.
- [ ] In separate RUNNING trials, change Notify → Close directly and verify the next close uses the new behavior without restart; change back to Notify and verify the existing confirmation appears.
- [ ] Smoke Pause-all/Stop-all with established Wave 4 semantics, event counts, and checkpoint clearing unchanged.
- **Evidence:** not collected.

### OP-T1-6 — Hourly mode, validation, drafts, and no Task 3 behavior — **PENDING**

- [ ] Fresh mode is off with no editors/Save. Enable it and confirm `¤` and `0.00` presentation.
- [ ] Save Unicode symbols and zero/positive decimal rates; verify trimmed values after restart.
- [ ] Confirm empty/control-only symbols and negative/NaN/infinite/malformed rates cannot be saved.
- [ ] Edit without Save, switch tabs, toggle mode off/on: no defaults persistence occurs and raw drafts remain.
- [ ] Confirm no timer-start rate prefill/opt-out, card rate/cost, or post-start rate editor; existing rated timers remain unchanged across mode toggles.
- **Evidence:** not collected.

### OP-T1-7 — Dual persistence, restart, and selected precedence — **PENDING**

- [ ] Change every setting through the UI; confirm one complete logical snapshot in the actual portable path and all six SQLite `settings` rows. Record the actual file contents/path and DB evidence; perform repeated saves to verify complete replacement on Windows.
- [ ] Close/reopen and confirm all values restore. Verify boot created no missing defaults/file and performed no canonical repair.
- [ ] With backups made, exercise controlled per-field file/DB conflicts, invalid file values, missing/partial sources, malformed values, and non-`notify` portable exit values. Confirm valid file > DB > default and invalid file field → DB → default without premature `notify` overwrite.
- [ ] Exercise unknown version (whole file rejected), duplicate keys (last wins), unknown/malformed lines, LF/CRLF, Unicode/`=` symbols, and complete snapshot replacement.
- **Evidence:** not collected.

### OP-T1-8 — Path fallback and dual-write failure behavior — **PENDING**

- [ ] Exercise normal exe-directory resolution and resolution-only fallback for unavailable exe path/parent; where APPDATA is unavailable, confirm the defined `./` location. Confirm no unplanned third copy.
- [ ] Make the chosen exe directory unwritable: confirm `Settings save error: portable settings write failure: {error}` and **no** fallback write elsewhere.
- [ ] Inject portable-file failure: confirm DB receives no new settings snapshot, cache/exit copy stay at last success, drafts survive, and no modal/panic/retry loop occurs.
- [ ] Inject DB failure after file success: confirm inline `Settings save error: database settings write failure: {error}` without a RUNNING timer, old cache/exit copy/drafts, and a newer complete file. Restart and verify the file value wins; make the next successful save and verify both backends converge.
- [ ] Record all paths/errors and do not claim cross-backend atomicity.
- **Evidence:** not collected.

### OP-T1-9 — Accessibility, independent gates, and failure follow-up — **PENDING**

- [ ] Navigate every Settings control and Save keyboard-only; confirm visible labels/accessibility names, editor-label association, default disabled visuals, and error row does not steal focus.
- [ ] After using one setting, immediately exercise every other settings group plus New timer, per-timer, History, Running Pause-all, crash, and exit-modal controls; confirm no cross-gate blocking.
- [ ] After accepted settings success and failure in a no-RUNNING session, remain idle: one follow-up presents the result, with no continuing busy-loop and no required gate-expiry animation.
- **Evidence:** not collected.

### OP-T1-10 — Regression and scope guard — **PENDING**

- [ ] Recheck create/backdating, Pause/Resume/Stop, Running Pause all, ticking, stable ordering, History Remove/Restore, info-window editing/snapshots, crash recovery, all exit options, checkpoint clear, and geometry restore.
- [ ] Confirm settings updates cause no timer event/reload/rate mutation; segment changes alter only elapsed formatting.
- [ ] Confirm no Task 2 whole-app orientation switch and no Task 3 per-timer rate behavior. Record regressions without patching during validation.
- **Evidence:** not collected.

## 7. Verification-step completion boundary

**Done:** static implementation/diff/source/test/docs verification; per-R and per-V report; existing final gate-log review; concrete fix steps; full PENDING operator checklist.

**Not done:** no source or project-documentation edits, no TODO update, no Tasks 2/3/4 work, no 4.5b adherence review, no 4.6 completion/commit, no new container gate, no Windows executable run, and no runtime/GUI/filesystem success claim.
