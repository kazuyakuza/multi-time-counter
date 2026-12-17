# Task 1 Front-end Technical Specification — Settings Tab, Stored Settings, and Time Display

- **Workflow step:** 4.1a only
- **Date:** 2026-12-17
- **Authority:** `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`, Task 1 only
- **Branch/version context:** `feat/wave5-settings-hourly-rate`, Cargo package `0.4.0`
- **Status:** normative implementation specification except for the explicitly open portable-persistence decisions D1–D4, which the Task 1 4.1b plan must resolve
- **Step boundary:** no implementation, `src/` edit, container gate, Windows runtime verification, TODO edit, or commit is performed by this document

## 1. Scope and technical baseline

Task 1 replaces the Settings placeholder with the complete settings form, boots and caches all settings, applies segment visibility to existing elapsed readouts, and persists accepted changes to both SQLite and a portable file. It also makes the exit-behavior selector effective through the existing Wave 4 close flow.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| State/rendering | New egui-free top-level `settings/` module; `AppState` privately owns one cached settings store; shell owns UI drafts; thin egui renderers |
| Existing domain types | Reuse `SegmentVisibility`, `HourlyRate`, the canonical four-option `ExitBehavior`, and the existing vertical/horizontal sizing type without duplicate behavior models |
| SQLite | Existing `settings` table and `SettingsRepository`; no schema or `SCHEMA_VERSION` change |
| Portable persistence | Required in addition to SQLite; exact container format/path/precedence and partial-write policy are D1–D4 below |
| Styling | Existing Body/Button text styles and default egui fonts/colors/theme plus exactly one new `style.rs` spacing token |
| TypeScript/CSS/routing/network API | Not applicable |
| Validation | Egui-free tests and the existing container gate after implementation; real Windows GUI/file behavior is operator-validated |

The following existing behavior remains binding except for the expressly specified settings-action repaint classification:

- The tab selector stays outside scrolling and remains the sole tab title. No duplicate `Settings` heading is introduced.
- Renderers queue actions and never access repositories, files, or domain mutation methods directly. The shell retains one post-render `ActionDrain`.
- The shell retains exactly two post-drain repaint call sites: the guarded immediate `ctx.request_repaint()` and the RUNNING-only 250 ms `request_repaint_after`.
- Frames read cached state. Settings SQLite/file reads occur at boot; accepted settings writes occur only in the drain. No per-frame DB/file read, timer reload, clock read, thread, or timer is added.
- Existing timer lifecycle, ordering, History Remove/Restore, info windows, checkpointing, close interception, geometry, and launch sizing remain unchanged.

### Explicitly out of scope

- **Task 2:** applying the saved orientation to Running, History, Settings, window minima, content fitting, or any full-app vertical/horizontal rearrangement. Task 1 keeps the shell's private orientation `Vertical` and preserves the reserved `fit_window_to_content` hook without calling it for a settings change.
- **Task 3:** per-timer hourly-rate opt-in/opt-out, pre-filling at creation, editing a timer rate, displaying rate/cost on cards, or changing timer creation. Task 1 changes only the app-level mode and defaults; existing timer rate data is never mutated.
- Task 4's later consolidated wave audit/documentation, and all implementation planning or implementation for Tasks 2–4.
- Reset/import/export settings, real-currency selection, localization, cloud sync, new native viewports, new dialogs, window geometry persistence changes, new SQL tables, or new dependencies without explicit 4.1b approval.

## 2. Fixed design decisions and 4.1b decision inputs

### 2.1 Fixed decisions

1. **One resolved settings snapshot:** `AppSettings` contains segment visibility, layout orientation, exit behavior, hourly-rate mode, and hourly-rate defaults. One `AppSettingsStore` owns the cached resolved value and both persistence backends. Parallel independent caches for exit behavior and the other settings are prohibited.
2. **Unify rather than duplicate exit state:** the canonical `ExitBehavior` enum/default/strict codec moves unchanged into the top-level settings module. The pure `close_directive` matrix stays in `app/exit_behavior.rs`. `AppSettingsStore` replaces `ExitBehaviorStore` in boot/AppState ownership so file-versus-DB precedence is resolved before any default write and so the selector cannot leave two disagreeing stores.
3. **Share orientation without forking sizing:** `LayoutOrientation` is the settings-owned `Vertical`/`Horizontal` value. `app/window_sizing.rs` imports/realiases it as its existing `WindowOrientation`, preserving sizing formulas/tests and shell call sites. No second orientation enum is created.
4. **Task 1 display behavior:** the cached `SegmentVisibility` is passed to every existing Running and History `TimerCard`; `format_hhmmss` performs the actual formatting. The initial-time creation editor remains HH/MM/SS and is not a timer elapsed readout.
5. **Immediate cached close behavior:** `TempusDeckApp::with_state` keeps its existing two-argument signature and initial cached `ExitBehavior` copy. After a successful drained exit-behavior update, `ActionDrain` refreshes that copy from `AppState`; a failed update leaves it unchanged. No close-time DB read is introduced.
6. **Granular deferred update:** one new `TabAction::UpdateSettings { update }` carries a `SettingsUpdate` enum with five granular variants. Granularity prevents two same-frame setting actions from overwriting unrelated fields with stale full snapshots.
7. **Explicit hourly-default save:** segment, orientation, exit, and mode controls queue their update on accepted change. Symbol/rate widgets edit shell-owned drafts and queue only through an explicit `Save hourly rate defaults` button. Typing, dragging, focus loss, Enter, tab switching, and hiding the mode section never persist by themselves.
8. **Defaults:** all segments visible, vertical list, notify before close, hourly-rate mode off, generic money symbol `¤`, and default hourly rate `0.0`. The `¤` value is the generic currency sign, not a selected real currency; zero is valid under the existing `HourlyRate` domain rule.
9. **Operator-visible save failure:** a settings persistence failure records one inline settings error and requests the existing immediate follow-up classification. The cached settings value changes only after the complete required dual save succeeds; backend partial-write handling is D4.
10. **Portable tests stay local:** portable-codec/path/store tests use real in-memory SQLite and, where real file I/O is needed, unique directories under the gitignored workspace `target/settings-tests/` with cleanup. No system temp directory, external temp crate, or global tool is introduced.

### 2.2 Open architect decisions D1–D4 — mandatory Task 1 4.1b outputs

The following are decision inputs, not implementer latitude. The 4.1b plan must pin every choice, its exact tests, and the corresponding operator procedure before coding. All other requirements in this spec remain binding.

| ID | Decision | Candidate options and constraints |
|---|---|---|
| **D1** | Portable file name and container format | Candidates: `tempusdeck-settings.txt` with a versioned UTF-8 plain `key=value` representation (**recommended**, std-only); `tempusdeck-settings.toml` using an approved TOML dependency or a fully specified std codec; JSON using an approved JSON dependency. Pin version header, logical keys, scalar codecs, escaping, UTF-8/LF/CRLF handling, unknown keys, duplicate keys, atomic replacement, and malformed-file behavior. Hand-written partial TOML/JSON parsing is rejected. No dependency or lockfile change is allowed without explicit plan approval. |
| **D2** | Path resolution and fallback | Primary candidate: `std::env::current_exe()?.parent()` beside the running `.exe`. Fallback candidate: the existing `%APPDATA%\TempusDeck` data directory through the `data_dir.rs` policy; alternatives are current-directory fallback or fatal boot. Pin missing-parent, non-Windows development runs, unwritable exe directory, fallback creation, and whether fallback occurs on resolution only or also on write failure. The recommended policy is exe-directory first, `%APPDATA%\TempusDeck` fallback, with no silent current-directory third location. |
| **D3** | Read precedence and source merge | Candidate: valid portable-file values win per field, SQLite supplies missing/invalid fields, then `AppSettings::default` (**recommended**); alternative: a valid whole file wins atomically and any malformed file falls back to the whole DB snapshot. Pin missing/malformed/partial sources, unknown versions, canonical repair/materialization, and conflict behavior. A valid portable exit value must never be overwritten by an eager Wave 4-style `notify` default before precedence is resolved. |
| **D4** | Dual-write order and failure recovery | Every accepted save writes both SQLite and the portable file. Pin write order, DB batching/transaction needs, atomic temporary-file/rename strategy, cache-update point, partial-success reconciliation, retry behavior, boot-fatal versus fallback errors, and exact error text sources. The in-memory cache may commit only after all required writes succeed. Do not claim cross-backend atomicity unless the plan actually supplies it. |

## 3. Component, state, and module contracts

### 3.1 New top-level egui-free `settings/` module

`src/lib.rs` adds `pub mod settings;`. The module owns values, validation, scalar codecs, persistence, and tests; it imports no `eframe` or `egui` type.

| File | Required responsibility |
|---|---|
| `src/settings/mod.rs` | Declare private implementation modules. Expose `AppSettingsStore`/`SettingsError` publicly only as needed by the binary boot; expose values/update types crate-visibly to `app/`. |
| `src/settings/app_settings.rs` | Private-field `AppSettings`, exact defaults, read-only accessors, and `SettingsUpdate` application to a cloned candidate. No persistence or UI. |
| `src/settings/layout_orientation.rs` | `LayoutOrientation::{Vertical, Horizontal}`, default `Vertical`, strict `vertical`/`horizontal` codec. No sizing formula. |
| `src/settings/exit_behavior.rs` | Canonical `ExitBehavior::{Close, Notify, PauseAll, StopAll}`, default `Notify`, and the existing strict lowercase codec moved unchanged. No close directive, repository, or UI. |
| `src/settings/hourly_rate_defaults.rs` | Private-field `HourlyRateDefaults` containing validated single-line symbol text and existing `HourlyRate`; defaults `¤`/`0.0`, canonical trimming/validation, accessors, and dirty-comparison support. |
| `src/settings/settings_codec.rs` | Strict scalar codecs and logical key constants shared as required by the selected D1 representation. Both-hidden and invalid rates are rejected through existing domain types. |
| `src/settings/portable_settings.rs` | D1/D2 file codec, path resolver, boot read, and complete-snapshot write. No UI or SQLite ownership. Exact internals follow the approved plan. |
| `src/settings/app_settings_store.rs` | Own `SettingsRepository`, portable backend, and one cached resolved `AppSettings`. Boot once; apply granular updates; save both backends; never query either backend from a frame accessor. |

`AppSettings` has private fields and read-only accessors for:

- `segment_visibility: SegmentVisibility`;
- `layout_orientation: LayoutOrientation`;
- `exit_behavior: ExitBehavior`;
- `hourly_rate_mode_enabled: bool`;
- `hourly_rate_defaults: HourlyRateDefaults`.

Use a parameter object for any multi-field construction; no constructor exceeds two arguments. `AppSettings` is `Clone` because the symbol is owned text. It need not be `Copy` or `Eq`.

`SettingsUpdate` has exactly:

```text
SegmentVisibility(SegmentVisibility)
LayoutOrientation(LayoutOrientation)
ExitBehavior(ExitBehavior)
HourlyRateMode(bool)
HourlyRateDefaults(HourlyRateDefaults)
```

The store's frame accessors are crate-visible and synchronous memory reads. Public boot construction returns a typed `SettingsError`; no public repository, file path, backend, or mutable cached snapshot is exposed.

### 3.2 App-side egui-free state and UI-session state

| File | Required responsibility |
|---|---|
| `src/app/app_state/settings.rs` **new private child** | `AppState::settings()` cached reference and `AppState::update_settings(update)` delegation to the privately owned store. No repository exposure and no timer reload. |
| `src/app/app_state/exit_behavior.rs` | Preserve the crate-visible cached `exit_behavior()` accessor but delegate to the unified settings store. |
| `src/app/settings_session.rs` **new** | Shell-owned `SettingsSession`: raw hourly-default symbol/rate drafts, optional settings save error, dirty/validation predicates, canonical reconciliation after a successful defaults save, and pure HH/SS toggle-enabled helpers. No egui, repository, file, clock, or timer state. |
| `src/app/tab_action.rs` **new** | Receive the existing `TabAction` enum from `tabs.rs` and add `UpdateSettings { update: SettingsUpdate }`. `tabs.rs` reuses/re-exports it crate-visibly so existing `super::tabs::TabAction` paths remain valid. |
| `src/app/action_drain/settings.rs` **new private child** | Handle `UpdateSettings`, update the shell's cached exit behavior after success, reconcile only hourly-default drafts after that specific success, and record failures. No clock or timer-list operation. |
| `src/app/debounce/settings.rs` **new private child** | `SettingsGates` plus `impl DebounceClock` methods for the five independent global settings gates. Parent-private clock/window helpers are reused. |

`SettingsSession` is created once in `TempusDeckApp::with_state` from the booted hourly defaults. It is not persisted, stored in `AppState`, or placed in egui memory. Disabling/re-enabling hourly mode and switching tabs retain unsaved drafts. A successful hourly-defaults save canonicalizes those drafts; an unrelated successful settings update must not erase dirty hourly drafts. Any accepted new settings interaction clears the previous save error before queueing; failure records the new full error and preserves drafts.

The pure segment-control helpers implement this exact matrix:

| Current valid visibility | HH checkbox enabled by invariant | SS checkbox enabled by invariant |
|---|---:|---:|
| HH shown, SS shown | yes | yes |
| HH shown, SS hidden | **no** — HH is the sole visible optional segment | yes |
| HH hidden, SS shown | yes | **no** — SS is the sole visible optional segment |

Each control's actual enabled predicate also requires its own settings gate. Compound predicates remain behind named helpers.

### 3.3 Thin renderer contracts

| File | Required responsibility |
|---|---|
| `src/app/settings_tab.rs` **new** | `SettingsTabView` parameter object, one vertical `ScrollArea`, fixed section order/gaps, conditional error row, and About last. Delegate the three choice sections and hourly section. |
| `src/app/settings_choice_controls.rs` **new** | Thin renderers for time-display checkboxes, orientation radios, and exit-behavior radios. Queue only validated copied updates through the shared parameter object. |
| `src/app/settings_hourly_rate.rs` **new** | Thin hourly-mode checkbox, conditional symbol/rate editors, validation-aware Save button, and queued copied defaults. No persistence or state ownership. |
| `src/app/tabs.rs` | Replace the placeholder with `SettingsTabView` construction. Add `settings_session` to `TabView`, supply cached settings from `AppState`, and pass cached segment visibility into every `TimerCard`. Move `TabAction` out as specified for the line cap. |
| `src/app/timer_card.rs` | Add read-only `segment_visibility` to its parameter object and replace `SegmentVisibility::all_visible()` in elapsed formatting with that cached value. Preserve buttons, dates, ordering, and all style metrics. |
| `src/app/tempus_deck_app.rs` | Own `SettingsSession`; pass it to `TabView` and `ActionDrain`; pass the cached shell exit-behavior field to the drain for success synchronization. Preserve constructor and frame order. |
| `src/app/style.rs` | Add only `SETTINGS_SECTION_SPACING: f32 = 12.0`. |
| `src/app/mod.rs` | Privately declare new app modules; remove the obsolete `ExitBehaviorStore` re-export. Do not publicly expose renderer/session/debounce internals. |

### 3.4 Boot and `AppStateSources`

The boot order becomes:

```text
data dir → database path → timer connection/repository
→ settings connection/repository → WindowGeometryStore single boot read
→ app-settings connection/repository → AppSettingsStore::boot(repository)
   [one resolved SQLite + portable load under D1–D3]
→ checkpoint connection/repository → CheckpointStore single boot load
→ machine timezone → AppStateSources → AppState::new
→ viewport/run_native → TempusDeckApp::with_state(creation_context, app_state)
```

`AppSettingsStore::boot` replaces the separate `ExitBehaviorStore::new` boot site after geometry and before checkpoint. `AppStateSources.settings_store` replaces `exit_behavior_store`; `AppState` privately owns the unified store. `main.rs` imports the public store from `tempusdeck::settings`, not through an app renderer re-export.

`TempusDeckApp::with_state` remains `(creation_context, app_state)`. It reads cached exit behavior and hourly defaults before moving `AppState`, initializes `SettingsSession`, runs `style::apply` once, and leaves `orientation: WindowOrientation::Vertical` unchanged in Task 1 regardless of the stored orientation control value.

## 4. Normative requirements

### R1 — Exact Settings control inventory and fixed order

Replace `Settings (implemented in Wave 5).` with one vertical `egui::ScrollArea` containing these sections top-to-bottom:

1. **Time display** — strong Body section label, then one `horizontal_wrapped` row: checkbox `Show HH (hours)`, read-only Body text `MM (minutes) is always shown`, checkbox `Show SS (seconds)`.
2. `SETTINGS_SECTION_SPACING`, then **Layout** — strong Body label, then one `horizontal_wrapped` radio row: `Vertical list`, then `Horizontal list`.
3. `SETTINGS_SECTION_SPACING`, then **Exit behavior** — strong Body label, then one `horizontal_wrapped` radio row in exact order: `Close directly`, `Notify before close`, `Pause all running timers`, `Stop all running timers`.
4. `SETTINGS_SECTION_SPACING`, then **Hourly rate** — strong Body label, then checkbox `Enable hourly rate mode`. Only while enabled, render in order: label/editor `Default money symbol`, label/editor `Default hourly rate`, then ordinary button `Save hourly rate defaults`.
5. If a save error exists, `SETTINGS_SECTION_SPACING`, then one Body error row `Settings save error: {error}` in the existing `ui.visuals().error_fg_color`.
6. `SETTINGS_SECTION_SPACING`, then **About** — strong Body label followed by exactly one read-only Body line `TempusDeck v<version>`.

No inner `Settings` heading, Save-all button, reset button, explanatory paragraph, MM checkbox, icon-only control, dialog, toast, loading spinner, extra link, or additional section is added. About is always the final section, including hourly-disabled, error, and scrolled states.

### R2 — Segment invariant, domain enforcement, and elapsed readouts

- HH and SS checkboxes initialize from cached `SegmentVisibility`; MM has no control and is always described as shown.
- Enforce §3.2's matrix through `ui.add_enabled` with default disabled visuals. When only HH remains visible, HH is checked and disabled; when only SS remains visible, SS is checked and disabled. The hidden segment's checkbox remains enabled so the user can restore it.
- On an accepted actual change, construct `SegmentVisibility::new(show_hours, show_seconds)`. Queue only `Ok(visibility)` as `SettingsUpdate::SegmentVisibility`; `TimeError::BothSegmentsHidden` queues nothing and produces no modal/toast. UI disabling is the first guard, not a replacement for domain validation.
- Store decoding and candidate construction also use `SegmentVisibility::new`; persisted `false/false`, `MM`-only, or malformed representations are rejected and handled under D3. Never add a bypass constructor or public mutable fields.
- Pass the cached visibility to every Running and History `TimerCard` and call the existing `format_hhmmss(seconds, visibility)`. Valid results are respectively `HH:MM:SS`, `MM:SS`, or `HH:MM`; hours remain uncapped and MM remains present.
- Keep the initial-time creation editors, lifecycle timestamps, event timestamps, and cost calculations unchanged. Keep the existing `--:--:--` elapsed-error placeholder unchanged in every visibility state; it is an error indicator, not a fabricated time value.

### R3 — Orientation value and Task 2 boundary

- `Vertical list` maps to `LayoutOrientation::Vertical` and is the default; `Horizontal list` maps to `Horizontal`.
- An accepted different radio selection marks only the orientation gate and queues `SettingsUpdate::LayoutOrientation` with the selected copied value. Clicking the already selected value queues nothing.
- The control displays the cached saved value after restart. Task 1 does **not** assign the shell's private `orientation` from it, call `fit_window_to_content`, change scroll direction, send viewport size commands, alter minima, or rearrange any tab.
- Preserve `WindowOrientation` as the sizing-facing alias/import of `LayoutOrientation`; all existing sizing formulas and tests continue to use it unchanged. The reserved hook is documentation only in this task.

### R4 — Exit-behavior selector and effective close behavior

- Map the four labels in R1 respectively to `Close`, `Notify`, `PauseAll`, `StopAll`; `Notify before close` is the default. Preserve the exact stored codecs `close`, `notify`, `pause_all`, `stop_all` and the existing pure close-directive matrix.
- An accepted different radio selection marks only the exit-setting gate and queues `SettingsUpdate::ExitBehavior`; clicking the selected option queues nothing.
- After a successful drained update, copy `AppState::exit_behavior()` into the shell's existing cached field before any later close request. Failure preserves the previous field. No renderer mutates the close flow directly.
- The existing native-close interception, modal, per-id Pause/Stop batches, post-drain authorized Close, and sole `on_exit` checkpoint clear remain unchanged. This task adds no new close action or close-time storage read.

### R5 — Hourly-rate mode, defaults, validation, and explicit save

- `Enable hourly rate mode` reflects the cached boolean, default false. An accepted toggle marks only the mode gate and queues `SettingsUpdate::HourlyRateMode(enabled)`.
- While disabled, hide the symbol editor, rate editor, and Save button. Their stored values and shell drafts are retained; no timer or timer-rate field is changed.
- While enabled, show both editors even when their values are unchanged. Use a labelled singleline `TextEdit` for symbol and a labelled `DragValue` for rate. Both use existing Body text and `labelled_by`; the symbol editor uses `desired_width(ui.available_width())`.
- Symbol save validation trims leading/trailing whitespace and rejects empty text and every Unicode control character. No real-currency allowlist, currency name, conversion, or locale lookup is introduced. Canonical saved text is the trimmed single-line value.
- Rate uses `.fixed_decimals(HOURLY_RATE_DECIMALS)` with `HOURLY_RATE_DECIMALS = 2`, `.speed(HOURLY_RATE_DRAG_SPEED)` with `HOURLY_RATE_DRAG_SPEED = 0.25`, range `0.0..=f64::MAX`, and `.update_while_editing(false)`. Its custom parser accepts only text that parses to `f64` and passes `HourlyRate::new`; negative, NaN, infinite, empty, and malformed input cannot be queued.
- `Save hourly rate defaults` is enabled only when the draft differs from the cached canonical defaults, the symbol/rate are valid, and the defaults gate is open; put the compound predicate behind a named helper. On accepted click, validate/copy `HourlyRateDefaults`, mark the defaults gate, clear the old settings error, and queue `SettingsUpdate::HourlyRateDefaults`.
- Editing, dragging, Enter, focus loss, mode toggling, and tab switching queue no defaults update. A successful defaults save reconciles the draft to canonical saved values. A failure preserves the raw draft and records the error.
- Task 1 never reads these defaults in `AppState::create_timer`, never adds rate controls elsewhere, and never removes/replaces existing timer `hourly_rate`/currency data when mode changes.

### R6 — About is read-only and uses the Cargo package version

Render the final line with exactly:

```text
format!("TempusDeck v{}", env!("CARGO_PKG_VERSION"))
```

For the current package it displays `TempusDeck v0.4.0`; do not hard-code `0.4.0`, wait for `1.0.0`, read a file/database version, or add build date, author, license, links, buttons, or a second About line. Use `ui.add(egui::Label::new(version_text).wrap_mode(egui::TextWrapMode::Extend))` so the single read-only line cannot wrap; do not use a disabled `TextEdit`.

### R7 — Style tokens and visual hierarchy

- Add exactly `SETTINGS_SECTION_SPACING: f32 = 12.0` to `src/app/style.rs` and use it only between the R1 sections/error/About blocks.
- Section labels are strong Body text (18 points), controls use existing Checkbox/Radio/Button/Body styles, and About/error use Body. Button text remains 16 points. No Heading-style inner tab title or new global text style is introduced.
- Use default egui widget/item spacing inside rows and between a label and its editor; no numeric literal spacing, fixed button width, custom color except the established error foreground, custom font, theme override, or per-control style override is allowed.
- `HOURLY_RATE_DECIMALS` and `HOURLY_RATE_DRAG_SPEED` are behavior constants in `settings_hourly_rate.rs`, not visual tokens in `style.rs`.
- Existing card, window-sizing, modal, info-window, and geometry constants remain frozen. Settings causes no native auto-resize and no estimate amendment in Task 1.

### R8 — Responsive layout, accessibility, and keyboard behavior

- Keep the tab selector outside the new Settings `ScrollArea`; all five sections, including About and any error, scroll together. Narrow widths use the specified `horizontal_wrapped` rows rather than custom breakpoints.
- Checkboxes and radio buttons use their full visible labels as accessible names. Editors use `labelled_by` with their visible labels. Save is an ordinary full-word button. About and MM are semantic read-only labels.
- Preserve standard egui Tab focus and Enter/Space activation for checkboxes, radios, and Save. Do not implement custom key handling, focus traps, tooltips as the sole labels, or an accessibility-id sentinel.
- Disabled controls use default `add_enabled` visuals and behavior. In particular, the sole remaining visible HH/SS checkbox is visibly checked but unavailable, while the hidden segment remains keyboard/mouse reachable.
- The settings error is inline Body text and never steals focus. No color-only validation state, flashing element, animation, web breakpoint, async loading state, or network behavior applies.

### R9 — Settings-session drafts and error lifecycle

- `SettingsSession` is initialized once from booted canonical hourly defaults and survives tab switches and mode hide/show for the process.
- Dirty comparison uses trimmed symbol text and the numeric `HourlyRate` amount against cached defaults. Unsaved edits do not alter `AppSettings`, close behavior, timer cards, SQLite, or the portable file.
- Every accepted settings control interaction clears the prior save error after its gate is marked and before its action is queued. A successful drained update leaves it cleared; a failure sets exactly `error.to_string()` from the typed settings save failure.
- Only successful `HourlyRateDefaults` reconciliation replaces both drafts with canonical cached values. Segment/orientation/exit/mode outcomes never reset dirty hourly drafts.
- The conditional error row is the only new error surface. No defensive timer reload, repeated retry loop, modal, panic, or silent cache mutation follows a settings failure.

### R10 — Deferred action payload and exact drain behavior

Add only this `TabAction` variant:

```text
UpdateSettings { update: SettingsUpdate }
```

The five `SettingsUpdate` variants in §3.1 are the complete payload set. Payloads are copied/cloned at interaction time; later edits cannot mutate a queued update.

`ActionDrain::drain_settings_update`:

1. Calls `AppState::update_settings(update)` once, with no clock read and no timer repository/list access.
2. On success, refreshes the shell exit-behavior copy from the unified cache, clears the session error, reconciles drafts only for `HourlyRateDefaults`, and contributes `repaint_required = true`.
3. On failure, records the full session error, preserves cached exit behavior and all drafts, performs no defensive timer reload/retry, and also contributes `repaint_required = true` so the error and unchanged cached controls are presented without requiring a RUNNING timer.
4. Processes multiple settings updates in queue order through granular candidate application; later actions cannot reset unrelated fields to a pre-render full snapshot.

No existing action's payload, clock discipline, persistence, info-window synchronization, rollback, or accepted-change classification changes. An empty following drain remains false.

### R11 — Resolved defaults, logical SQLite keys, and scalar codecs

The resolved no-source defaults are exactly:

| Setting | Default | Logical key | Canonical scalar value(s) |
|---|---|---|---|
| Segment visibility | `SegmentVisibility::all_visible()` | `time.segment_visibility` | `hh:mm:ss`, `mm:ss`, `hh:mm` |
| Orientation | `Vertical` | `layout.orientation` | `vertical`, `horizontal` |
| Exit behavior | `Notify` | `exit.behavior` | existing `close`, `notify`, `pause_all`, `stop_all` |
| Hourly-rate mode | `false` | `hourly_rate.mode` | `false`, `true` |
| Default money symbol | `¤` | `hourly_rate.default_symbol` | validated trimmed UTF-8 text |
| Default hourly rate | `0.0` | `hourly_rate.default_rate` | canonical finite non-negative `HourlyRate::amount().to_string()` |

Parsers are strict about enumerated text; no case folding or enumerated-value trimming is added. Segment parsing constructs the domain type and rejects every both-hidden representation. Rate parsing uses `HourlyRate::new` and rejects negative/non-finite values. Symbol validation follows R5. `window.geometry` is not part of `AppSettings` and remains solely owned by `WindowGeometryStore`.

The 4.1b plan may place these logical keys/scalars inside the chosen D1 portable container but may not rename or reinterpret the existing `exit.behavior` DB contract. Missing/malformed/source-conflict resolution and canonical repair follow D3; no default write may precede resolution.

### R12 — Store save cadence, dual persistence, and cache semantics

- `AppSettingsStore::boot` performs the only production settings load: the resolved SQLite reads and one portable read before the window opens. Cached `settings()`/`exit_behavior()`/card rendering never invokes SQLite or file I/O.
- An accepted `SettingsUpdate` clones the cached snapshot, changes only its granular field, and attempts the logical complete-snapshot save to both the SQLite `settings` table and the D1/D2 portable destination. Save frequency is bounded by accepted debounced interactions, never frames or clean exit.
- Use the existing `SettingsRepository`/generic SQL; no schema or `SCHEMA_VERSION` change. D4 decides whether a repository batch/transaction is needed and exact file replacement mechanics.
- Replace the cached snapshot only after every required write succeeds. On any failure, keep the old cache and surface the typed error through `SettingsSession`. D4 must define how an already-written backend is reconciled without falsely reporting cache success.
- There is no settings save from `on_exit`, `Drop`, a renderer, a frame accessor, timer creation, or checkpoint scheduling. Boot repair/default materialization, if selected under D3, is explicitly planned and never overrides a higher-precedence valid source.

### R13 — Portable-file choices are plan-gated, not implementer choices

Before implementation, the Task 1 4.1b plan must record D1–D4 in one decision section and translate them into exact codecs/path algorithms, save order, errors, tests, and operator steps.

- Prefer a std-only versioned key/value file beside the executable with the existing data directory as the defined fallback, and valid file values taking precedence on read. This is a recommendation to the architect, not an approved final mechanism.
- TOML/JSON or any helper dependency requires explicit plan approval plus lockfile treatment. The implementer may not add a dependency merely because it simplifies escaping.
- Both backends are written on every accepted save regardless of which wins on read. A file is not a replacement for SQLite, and SQLite is not silently dropped when portable writing fails.
- The final plan must make OP-T1-7/8 concrete with the selected filename, location, precedence, and failure procedure. Until then, those operator items remain PENDING and no GUI/persistence success is claimed.

### R14 — Boot and constructor wiring are exact

Implement §3.4's order and ownership. In particular:

- The unified app-settings store loads after `WindowGeometryStore` and before `CheckpointStore`; the former standalone `ExitBehaviorStore` load is removed, not duplicated later.
- Portable path resolution/read and all SQLite settings reads complete before `AppState::new` and `eframe::run_native`.
- `AppStateSources` carries `settings_store`, not both it and `exit_behavior_store`. Existing test fixtures construct one unified default store with independent in-memory settings storage and no real operator file.
- `TempusDeckApp::with_state` retains two arguments, initializes `SettingsSession` from cached defaults, and keeps its private sizing orientation vertical in Task 1.
- Boot failures follow the D2/D4 policy through a typed `BootError` extension; existing storage/timezone failures retain their behavior. There is no lazy post-window settings load or per-frame recovery read.

### R15 — Ownership, shared-type, and module boundaries

- `settings/` is egui-free and owns no timer repository. `AppState` owns the store privately; the shell owns only UI-session drafts/error and its existing copied exit behavior.
- `SegmentVisibility` remains in `time/`; `HourlyRate` remains in `domain/`. Move only the shared `ExitBehavior` value/codec and orientation value as specified; the close directive and sizing formulas remain in `app/`.
- Renderer files have no `AppState`, repository, file path, `std::fs`, clock, or domain mutation access. `ActionDrain` and `AppState` contain all settings mutations.
- Move `TabAction` to `tab_action.rs`, put settings gate methods/state in `debounce/settings.rs`, and put the settings drain handler in `action_drain/settings.rs`. These are mandatory cap-safe boundaries, not optional refactors.
- Update `app_state_test_helpers.rs` and action-drain fixtures to the unified `AppStateSources` without real file access, checkpoint side effects, widened visibility, or duplicated default stores.

### R16 — Five independent global settings debounce gates

Add these optional-`Instant` global gates under one `SettingsGates` field in `DebounceClock`, all initialized `None` in production/test constructors and all using the existing private 300 ms `DEBOUNCE_WINDOW`:

| Logical setting | Allow/mark methods | Scope |
|---|---|---|
| Segment visibility | `allow_segment_visibility` / `mark_segment_visibility_used` | Shared by HH and SS |
| Orientation | `allow_layout_orientation` / `mark_layout_orientation_used` | Shared by both radios |
| Exit behavior | `allow_exit_behavior_setting` / `mark_exit_behavior_setting_used` | Shared by four radios; distinct from exit-modal Close/Cancel |
| Hourly-rate mode | `allow_hourly_rate_mode` / `mark_hourly_rate_mode_used` | Mode checkbox only |
| Hourly-rate defaults | `allow_hourly_rate_defaults` / `mark_hourly_rate_defaults_used` | Save defaults button only |

Every accepted settings click follows allow → `add_enabled` → domain/value validation → mark matching gate → clear old error → queue. For symbol/rate editing, only Save is gated; editors remain usable and editing never marks a gate.

No sentinel timer id and no new `DebounceAction` key is permitted. Each new gate is independent of the other four and every existing creation, Restore, Pause-all, crash, exit-modal, and timer-keyed gate. No periodic repaint is added solely to animate gate expiry.

### R17 — Repaint, DB/file access, clock, and performance budget

- Keep the existing two shell repaint call sites and their order. Extend only the drain's accepted-change matrix with R10's settings success/failure outcomes. Both return true because success changes resolved state and failure changes the inline session error; the following empty drain returns false and cannot self-sustain a loop.
- Accepted segment updates therefore supply an immediate follow-up for Running/History formatting. Accepted orientation updates do not rearrange layout. Accepted defaults/mode updates cause no timer-card cost/rate rendering in Task 1.
- No renderer/store/session requests repaint. No additional request for gate expiry, About, tab switching, or ordinary frames is introduced.
- Production settings reads are boot-only; writes are accepted-drain-only; timer repository reads/reloads and info-window snapshot synchronization are not triggered by settings updates.
- Settings actions read no wall clock. Existing one display `now_unix()` plus per-drained Create/Apply reads remain unchanged; debounce keeps its sanctioned injected `Instant` exception.
- Ordinary Settings frames do fixed-size cached reads and widget construction only: no DB/file I/O, timer clone, settings snapshot clone, id vector, sort, or rate calculation. A full `AppSettings` candidate is cloned only on an accepted drained update; hourly draft cloning occurs only on accepted Save.

### R18 — Required value, codec, and UI-state tests

Add egui-free `#[path]` test modules beside their owning top-level settings/app modules, keeping each file ≤200 lines and each test/helper ≤50 lines. Use `src/settings/app_settings_tests.rs`, `layout_orientation_tests.rs`, `exit_behavior_tests.rs`, `hourly_rate_defaults_tests.rs`, `settings_codec_tests.rs`, and `src/app/settings_session_tests.rs`, declared from their respective production owners. Cover at least:

1. `default_settings_are_exact`: all visible, Vertical, Notify, mode off, `¤`, and `0.0`.
2. `segment_codec_round_trips_every_valid_state_and_rejects_both_hidden`: all three valid states, `MM`-only/both-false, wrong case, whitespace, unknown text; assert `TimeError::BothSegmentsHidden` where constructed from two false flags.
3. `orientation_and_exit_codecs_are_strict`: both orientations/defaults and all four exit values plus malformed/case/whitespace rejection; preserve the complete existing 4×2 close-directive matrix in app tests.
4. `hourly_defaults_validate_and_canonicalize`: trimming, empty/control rejection, `¤`/Unicode symbols, zero/decimal rate, and negative/NaN/infinity rejection through `HourlyRate`.
5. `segment_toggle_enabled_matrix_never_allows_both_hidden`: the exact three-state table and restoration path for the hidden segment.
6. `settings_session_dirty_save_reconcile_and_failure_semantics`: dirty detection, invalid-save rejection, successful canonical reconciliation, unrelated-update draft preservation, hide/show retention, and failure/error retention.
7. `settings_update_application_is_granular`: each update variant changes only its own field on a cloned candidate and preserves all other values.

Existing `SegmentVisibility`, `HourlyRate`, and `format_hhmmss` suites remain unchanged and authoritative for domain/format math. R6's exact About expression is verified statically and by OP-T1-1; no redundant hard-coded version test or production version constant is added.

### R19 — Required store, portable codec/path, and persistence tests

Using real in-memory SQLite and the D1–D4-approved backend, add `src/settings/app_settings_store_tests.rs` and `src/settings/portable_settings_tests.rs` as compact `#[path]` suites declared from their production owners. Cover:

1. Empty-source boot returns exact defaults and performs only the planned canonical materialization.
2. Every granular update round-trips through reconstruction and changes only its own field; both SQLite and the portable file contain the complete resolved snapshot after save.
3. Cached-read isolation: direct backend mutation after boot does not alter frame accessors until an explicit successful store operation/reconstruction.
4. Valid/missing/malformed/partial/conflicting file and DB sources implement D3 exactly, including a portable non-`notify` exit value proving no premature `notify` overwrite.
5. D1 codec cases: version, unknown/duplicate keys if applicable, escaping/Unicode/`=` in symbols, LF/CRLF policy, malformed numbers/enums, unknown version, and complete snapshot replacement.
6. D2 pure path-resolution cases with injected executable parents/APPDATA values; no test depends on the real developer `.exe` location.
7. D4 DB failure, portable failure, and second-backend partial failure prove exact write order, error propagation, unchanged cache, reconciliation/retry behavior, and no false success.
8. Real file tests, if needed by the chosen mechanism, use unique `target/settings-tests/` subdirectories and clean them up; in-memory SQLite remains mandatory. No global temp crate/directory or real operator file is used.

### R20 — Required settings debounce tests

Add `src/app/debounce/settings_tests.rs` as a `#[path]` child of `debounce/settings.rs` with a local fake-`Instant` fixture:

1. Each of the five gates is initially open, closed at 299 ms after its own mark, and open at 300 ms.
2. Each new gate is independent of the other four in both directions.
3. Every new gate is independent of all existing global and timer-keyed gates in both directions, explicitly including exit-modal Close/Cancel and Running Pause-all.
4. Marking segment, orientation, exit-setting, mode, or defaults gates does not mark any per-timer Transition gate.

Use small marker-closure arrays/helpers to respect file/method caps; do not enlarge the frozen existing debounce test files or add a sentinel id.

### R21 — Required drain integration and regression tests

Add `src/app/action_drain/settings_tests.rs` through the settings drain child, reusing shared in-memory fixtures where possible:

1. `accepted_settings_updates_persist_and_require_repaint`: each update type returns true, updates only its cached field, writes both backends, and leaves timer lists/events untouched.
2. `exit_behavior_success_refreshes_shell_copy_and_failure_preserves_it`: success affects the copied behavior without a close-time DB read; injected save failure leaves the old value.
3. `settings_failure_records_error_and_requires_followup`: cache/drafts remain old, full inline error is recorded, no timer reload/retry occurs, result is true, and a following empty drain is false.
4. `hourly_defaults_success_reconciles_only_defaults_drafts`: dirty drafts canonicalize on defaults success, survive unrelated updates and failure, and no create-timer behavior changes.
5. `hourly_mode_toggle_preserves_existing_timer_rates`: with pre-seeded rated RUNNING and STOPPED timers, enable then disable mode and assert ids, states, optional rate amounts, timestamps, and complete event lists are unchanged.
6. `settings_actions_are_granular_in_queue_order`: two updates drained together retain both fields rather than losing the first through a stale full snapshot.
7. Existing app-state, sizing, geometry, exit directive, checkpoint, close drain, History, info-window, debounce, domain, persistence, and repaint suites remain and pass after fixture adaptation. No existing assertion is weakened to accommodate the new store.

Static verification separately proves `TimerCard` consumes cached visibility and Settings renderers construct the specified actions; egui-free tests do not claim pixel/click evidence.

### R22 — File limits, implementation restrictions, and quality rules

- Every touched/new `src/` file is ≤200 lines; every function/test body is ≤50 lines; maximum nesting depth is 2; methods have at most 2 arguments or use a parameter object; members are private by default; names are self-documenting; multi-section statement conditions use named helpers; no commented-out code or magic numbers.
- The current near-cap files require the specified extraction strategy: `tabs.rs` 195, `debounce.rs` 193, `action_drain.rs` 189, `app_state.rs` 197, `timer_card.rs` 189, and `tempus_deck_app.rs` 175 at specification time. The 4.1b plan must recheck counts before coding.
- `debounce.rs` gains only the child declaration/import, one `SettingsGates` field, and constructor initialization; the five fields/method sets live in its child. `action_drain.rs` gains only the child declaration, two parameter fields, one match arm, and no settings handler body.
- Replace `exit_behavior_store` with `settings_store` in `AppState`/`AppStateSources` rather than adding a parallel field. Move `TabAction` and use the new renderers rather than compressing unrelated code or deleting comments/tests.
- If these exact boundaries cannot fit, STOP and return to the planner. Do not widen visibility, create another architecture, silently drop dual persistence, or choose D1–D4 locally.

### R23 — Required implementation gate

After later `src/` implementation, call `alpine-vm_vm_status`, then run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED` for fmt-check, locked check, all existing/new tests, and clippy. Host Cargo is prohibited. No gate is run during this 4.1a specification step, and container success is never Windows GUI, keyboard, filesystem-fallback, or dual-persistence runtime evidence.

### R24 — Documentation, evidence, and Task 1 scope boundaries

During Task 1's later documentation step:

- `docs/egui-ui-conventions.md`: add the exact Settings layout/invariant/actions/gates/drafts/errors, the settings success/failure repaint classification, boot/cached persistence cadence, style token, module/test placement, and the final D1–D4 mechanism without presenting Task 2/3 behavior as implemented.
- `.agent/project-info/architecture.md`: replace the planned settings description with the unified store/value/module map, resolved boot order, scalar/persistence mechanism, close-copy synchronization, segment-card data flow, and explicit orientation/per-timer-rate boundaries.
- `.agent/project-structure.md`: list every new top-level settings/app module and test, the `TabAction` extraction, unified `AppStateSources`, shared-type moves, and current Cargo version accurately.

Carry OP-T1-1 through OP-T1-10 into the 4.5a report with initial **PENDING** results. Container output must not be used as GUI evidence. Do not modify the TODO in this step, create another TODO, implement Tasks 2/3/4, change roadmap/brief/product scope, add a changelog entry, or claim that portable behavior passed before real Windows validation.

## 5. Verification matrix

The 4.5a verifier must record PASS/FAIL with file/line or test-log evidence for every row. GUI/filesystem-runtime claims remain operator evidence.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | Settings has exactly the pinned five sections and control order inside one vertical ScrollArea; selector stays outside and no duplicate Settings title/extra control exists. |
| V2 | R1, R6 | Hourly-disabled/error/scrolled states keep About last; placeholder text is gone and the only About content is one read-only package-version line. |
| V3 | R2 | The three valid visibility states produce the exact HH/SS enabled matrix; sole visible toggle is checked/disabled and hidden toggle remains enabled. |
| V4 | R2, R18 | Domain construction/decoding rejects both hidden; cached visibility reaches every Running/History card and existing formatter tests cover all three output shapes. |
| V5 | R3 | Orientation radios persist vertical/horizontal values, while shell orientation, fit hook, tab arrangement, minima, and viewport commands remain unchanged in Task 1. |
| V6 | R4 | Four exact labels/default/codecs map correctly; successful drain refreshes shell behavior and failure preserves it without changing Wave 4 close mechanics. |
| V7 | R5 | Mode defaults off; editors/Save appear only when enabled; symbol/rate validation, dirty Save predicate, copied payload, and draft retention match the spec. |
| V8 | R6 | About uses `env!("CARGO_PKG_VERSION")` with exact `TempusDeck v` prefix and no hard-coded version/additional line. |
| V9 | R7 | Only `SETTINGS_SECTION_SPACING = 12.0` is added; all text/controls use existing styles/default theme and no frozen metric changes. |
| V10 | R8 | Wrapping/scrolling, `labelled_by`, full accessible names, standard keyboard controls, default disabled visuals, and inline non-focus-stealing error are present. |
| V11 | R9 | Session drafts survive hide/show/tab/unrelated updates; only defaults success canonicalizes them; failures preserve drafts and set exactly one error. |
| V12 | R10 | Only `TabAction::UpdateSettings` is added, with the five granular copied `SettingsUpdate` payloads and no renderer-side persistence/mutation. |
| V13 | R10, R12 | Drain saves through AppState in queue order, has no clock/timer operation, reconciles only defaults drafts, and preserves all existing action arms/classifications. |
| V14 | R11 | Defaults, six logical keys, strict scalar codecs, and untouched `window.geometry` ownership match the table; no early default overrides a valid source. |
| V15 | R12, R19 | Both backends receive complete snapshots on accepted save; cache commits only after required success; D4 failures preserve cache and surface typed errors. |
| V16 | R13 | 4.1b explicitly pins D1–D4, no unapproved dependency exists, and portable operator steps use the chosen rather than an assumed mechanism. |
| V17 | R14 | Boot loads unified settings after geometry and before checkpoint, removes standalone exit-store boot, preserves two-argument `with_state`, and performs no lazy load. |
| V18 | R15 | Top-level settings/store/AppState/session/renderer ownership and shared-type moves match the contracts; no repository/file access leaks into renderers. |
| V19 | R16 | Exactly five global optional-Instant settings gates exist with 300 ms reuse, no sentinel/new DebounceAction, and distinct exit-setting/exit-modal gates. |
| V20 | R16, R20 | All 299/300 and full bidirectional independence tests pass without changing frozen debounce suites or marking per-timer transitions. |
| V21 | R10, R17 | Settings success/failure return true, following empty drain is false, and the shell still has exactly the two existing post-drain repaint sites in order. |
| V22 | R17 | No per-frame settings DB/file I/O, timer reload/sync, snapshot clone, settings clock read, new cadence, or busy-loop exists; accepted-only allocations match budget. |
| V23 | R18 | All named default/codec/invariant/session tests exist and pass without egui; existing domain/time tests remain unchanged. |
| V24 | R19 | Store tests use real in-memory SQLite and cover round trips, cache isolation, D1–D4 edge cases, and both-backend failure/recovery without external temp state. |
| V25 | R20 | Settings gate suite covers every gate boundary and independence relationship within file/method caps. |
| V26 | R21 | Drain tests prove success, failure, granular queueing, exit-copy synchronization, defaults-only reconciliation, and no-self-loop behavior. |
| V27 | R2, R5, R21 | Mode toggles preserve all pre-seeded timer rate/event/state data; Task 1 adds no per-timer rate creation/editing or whole-app orientation behavior. |
| V28 | R22 | Every touched source/test file meets 200/50-line, depth, argument, privacy, naming, condition, commented-code, and magic-number rules with the mandated extractions. |
| V29 | R23 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V30 | R24 | Conventions, architecture, and structure accurately describe the final Task 1 mechanism and test/module map without claiming pending runtime evidence. |
| V31 | R1–R24 | Diff contains no Task 2 layout application, Task 3 per-timer behavior, Task 4 consolidated work, schema/version/changelog/roadmap change, or unrelated refactor. |
| V32 | R24 | OP-T1-1 through OP-T1-10 are carried with honest PENDING/results and are never inferred from container success. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows operator pass with the Task 1 executable. Back up the operator database and any existing portable settings file before conflict/failure trials. Container success cannot mark any item passed.

### OP-T1-1 — Fixed layout, scrolling, and About

Open Settings with hourly mode disabled. Confirm section order Time display → Layout → Exit behavior → Hourly rate → About, with no duplicate Settings heading or placeholder. Enable hourly mode and confirm its symbol/rate/Save controls appear in that order before About. Shrink the window vertically and horizontally: the selector remains reachable, choice rows wrap, every section including About scrolls into view, and no native auto-resize occurs. Confirm the current build ends with exactly one read-only `TempusDeck v0.4.0` line and no editor/link/button.

### OP-T1-2 — Segment matrix and actual Running/History formatting

With Running and stopped History timers present, start with both HH and SS checked. Hide HH: Running and History elapsed values use `MM:SS`, MM remains visible, HH is unchecked and enabled, and SS is checked and disabled. Restore HH, then hide SS: values use `HH:MM`, HH is checked and disabled, and SS is unchecked and enabled. Restore both and confirm `HH:MM:SS`, including a timer over one hour. Confirm the Running initial-time editor still has HH/MM/SS and no operation creates a both-hidden/MM-only timer readout.

### OP-T1-3 — Segment keyboard, debounce, and restart persistence

Navigate the HH/SS checkboxes by Tab and toggle with Enter and Space in separate trials. Confirm the sole visible checked checkbox cannot be deactivated by mouse or keyboard while the hidden one remains available. Rapidly alternate valid changes and confirm only gate-accepted actions save, with no both-hidden transient state. Close/reopen after each valid visibility choice and confirm both the Settings controls and Running/History formats restore the saved value.

### OP-T1-4 — Orientation selection is durable but intentionally not applied yet

Select `Horizontal list`: the radio changes once per accepted interaction and survives restart, but Running, History, Settings, scroll directions, window size/minima, and card arrangement remain vertical in Task 1. Repeat with `Vertical list`, the default on a fresh settings source. Rapidly click both radios and confirm the independent 300 ms gate prevents duplicate accepted changes without blocking unrelated settings controls.

### OP-T1-5 — Exit selector persistence and immediate cached behavior

Select and restart with each of `Close directly`, `Notify before close`, `Pause all running timers`, and `Stop all running timers`; confirm the saved radio and corresponding stored value restore correctly. In separate RUNNING-timer trials, change from Notify to Close directly and verify the next close request uses Close directly without requiring an app restart; change back to Notify and verify the next request presents the existing confirmation. Smoke Pause-all/Stop-all selections without changing their established Wave 4 semantics, event counts, or checkpoint clear behavior.

### OP-T1-6 — Hourly mode, validation, drafts, and no Task 3 behavior

Fresh settings show mode off and no symbol/rate/Save controls. Enable it and confirm default `¤` and `0.00` presentation. Enter a Unicode generic symbol and zero/positive decimal rates, then Save and restart to verify exact trimmed values. Confirm empty/control-only symbols and negative/NaN/infinite/malformed rates cannot be saved. Edit drafts without Save, switch tabs and toggle mode off/on: no persistence occurs and drafts remain. Confirm no timer-start rate prefill/opt-out, card rate/cost, or post-start rate editor appears in Task 1, and existing timers do not change when mode toggles.

### OP-T1-7 — Dual persistence, restart, and selected precedence

Using the D1–D3-pinned filename/location/format, change every setting through the UI and confirm one complete logical snapshot exists both beside/fallback-relative to the executable as planned and in the SQLite `settings` rows. Close/reopen and confirm all values restore. Back up files, then create controlled file-versus-DB conflicts and missing/malformed/partial-source cases. Confirm the approved precedence, defaults, unknown-version handling, and canonical repair exactly; include a portable exit value other than `notify` to prove no premature default overwrite. Record actual paths and evidence rather than assuming the recommended candidate was selected.

### OP-T1-8 — Path fallback and dual-write failure behavior

Run the D2-pinned exe-directory and fallback-location trials, including an unavailable/unwritable primary location where the plan defines fallback. Confirm no unplanned current-directory/third settings copy appears. Under controlled D4 DB-first/file-first and second-backend failure trials, confirm the inline `Settings save error: {error}` appears without a RUNNING timer, the cached controls/exit behavior remain at the last successful values, drafts survive, no retry loop/modal/panic occurs, and subsequent retry/restart reconciliation matches the plan. Verify no cross-backend atomicity claim beyond actual observed behavior.

### OP-T1-9 — Accessibility, independent gates, and failure follow-up

Use keyboard-only navigation through every Settings control and Save. Confirm visible labels match accessible names, editors are associated with labels, disabled visuals match other egui controls, and the error row does not steal focus. After using one setting, immediately exercise each other settings group and existing New timer/per-timer/History/exit-modal controls to confirm no cross-gate blocking. After an accepted settings success or failure in a no-RUNNING session, remain idle and confirm one follow-up presents the result with no continuing repaint busy-loop; no gate-expiry animation is required without another supplied frame.

### OP-T1-10 — Regression and scope guard

Recheck ordinary create/backdating, Pause/Resume/Stop, Running Pause all, ticking, stable ordering, History Remove/Restore, info-window editing/snapshots, crash recovery, all existing exit options, checkpoint clear, and geometry restore. Confirm settings updates cause no timer event/reload/rate mutation and segment changes alter only elapsed formatting. Confirm no Task 2 full-app orientation switch and no Task 3 per-timer rate behavior were introduced. Record any regression without patching during validation.

## 7. 4.5a traceability and completion criteria

Task 1 front-end verification must report R1–R24 and V1–V32 individually, cite source/test evidence, and carry OP-T1-1..10 as PENDING until real Windows evidence exists. Any implementer change to control order/labels, invariant, defaults, explicit-save behavior, state ownership, action payloads, debounce independence, repaint classification, boot order, module extraction, or Task 2/3 boundary is a specification deviation, not a local implementation detail. D1–D4 changes are valid only when explicitly decided in the Task 1 4.1b plan.

Implementation is specification-complete only when:

1. Every pinned control renders in order, enforces never-both-hidden in UI and domain, and About uses the Cargo version.
2. One boot-resolved cached settings value drives segment formatting, the exit selector's close behavior, and the value-only orientation control without per-frame storage reads.
3. Hourly mode/defaults use validated deferred updates and explicit defaults Save without touching existing timer rates or implementing Task 3 behavior.
4. Accepted updates write both backends under the approved D1–D4 policy, failures preserve cache/drafts and surface one inline error, and settings outcomes use the existing immediate repaint site without a busy-loop.
5. Required egui-free, in-memory SQLite, portable, drain, debounce, regression, file-cap, and container checks pass, while every Windows operator item remains honestly PENDING until executed.
