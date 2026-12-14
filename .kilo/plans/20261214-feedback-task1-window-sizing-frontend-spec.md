# Task 1 Front-end Technical Specification — Persisted Window Geometry and Mode Sizing

Date: 2026-12-14  
Source TODO: `.agent/todos/20261214/20261214-todo-1.md`, Task 1 only  
Global decisions: `.kilo/plans/20261214-operator-feedback-batch.md`, decisions 1 and 10  
Stack: Rust 1.99.1, edition 2021, eframe/egui 0.31.1, SQLite through `rusqlite`, Windows desktop  
Verification model: egui-free unit tests plus the container gate; Windows GUI behavior remains operator-validated

## 1. Scope and fixed decisions

This specification replaces launch-time content fitting with persisted-geometry restoration, retains content estimation only as the no-valid-record launch fallback, and defines the vertical/horizontal fit functions that Wave 5 will invoke after an orientation switch.

**R1 — Persist the main native viewport geometry.** Persist the inner size and outer top-left position of the main window in the existing SQLite `settings` table. Do not persist geometry for the in-app timer info windows. Do not use eframe's separate persistence feature or add a settings file in this task.

**R2 — Restore before fitting.** A valid persisted inner size takes precedence over timer-count content estimation on every launch. Content estimation is used at launch only when the record is missing or invalid. A restored window is subsequently clamped; it is never resized to the current timer count.

**R3 — Fit on orientation switch only after launch fallback.** After the one-shot launch sizing, creating, pausing, resuming, stopping, changing tabs, and ordinary frames must not auto-fit the main window. The reusable `fit_window_to_content` path is reserved for the Wave 5 orientation-switch hook. Task 1 does not add the switch or change list rendering.

**R4 — Preserve accepted risks and unrelated behavior.** Monitor-size `None` remains an accepted no-cap/no-retry risk, estimate drift is not fixed by tuning local constants, and Q1 stale-frame behavior is out of scope. Repaint cadence, debounce, timer ordering, tab behavior, and info-window behavior remain unchanged.

### Out of scope

- Horizontal/vertical UI controls, settings persistence for orientation, and horizontal list rendering (Wave 5).
- Off-screen position recovery, monitor-origin/work-area calculations, and persistence of minimized, maximized, or fullscreen flags.
- Schema migration, new dependencies, portable settings-file work, and the About section.
- Changes to Tasks 2–6 or their implementation plans.

## 2. Module boundaries and contracts

**R5 — Keep formulas and persistence adapters egui-free and keep the shell thin.** Implement the following fixed boundaries; do not move sizing math into `main.rs` or `tempus_deck_app.rs`.

| File | Required responsibility and contract |
| --- | --- |
| `src/app/window_geometry.rs` — new | egui-free `WindowGeometry` value with private fields, `new(inner_size: (f32, f32), outer_position: (f32, f32)) -> Option<Self>` validation, tuple-returning inner-size/outer-position accessors, and versioned text encoding/decoding. `WindowGeometryStore` owns `SettingsRepository`, reads once during construction, caches `Option<WindowGeometry>`, exposes the cached restore value without further DB access, and saves through one `set` call. It imports no eframe/egui type. |
| `src/app/window_geometry_tests.rs` — new | `#[path]` tests for the codec, validation, cached-read behavior, and save/reconstruct/restore round trip. Tests may access the parent module's private repository to reconstruct the store; no production test-only accessor is needed. |
| `src/app/window_sizing.rs` | Own all size formulas and clamps. Add an app-private `WindowOrientation` (`Vertical`, `Horizontal`), small DTOs for timer counts/size constraints/launch input, and functions with at most two arguments: `content_size`, `launch_size`, `constrain_size`, and `minimum_size`. Keep separate `vertical_content_size` and `horizontal_content_size` helpers. `launch_size` selects restored size first, otherwise `content_size`. |
| `src/app/window_sizing_tests.rs` | Preserve applicable vertical regression expectations and add horizontal, restore-precedence, floor/cap, and guard tests from section 10. |
| `src/app/app_state.rs` | Add a private `WindowGeometryStore` field and a corresponding public `AppStateSources` DTO field. Expose the cached restored geometry by value and provide a crate-visible save method for the shell. Timer state operations remain unchanged. Keep the file within the 200-line limit. |
| `src/app/app_state_test_helpers.rs` | Construct an in-memory `SettingsRepository` and `WindowGeometryStore` for every test `AppStateSources`; use a separate in-memory connection from the timer repository. |
| `src/main.rs` | Open a second connection to the same SQLite file for `SettingsRepository`, construct `WindowGeometryStore` (its single boot read), and add it to `AppStateSources`. Build the viewport with the selected initial inner size, restored outer position when present, and native monitor clamping enabled. |
| `src/app/tempus_deck_app.rs` | Keep the one-shot launch guard; restore-clamp or fallback-fit exactly once. Cache the latest valid geometry in memory during `update`, and write it once from `eframe::App::on_exit`. The reusable fit method dispatches by the current orientation and sends both minimum-size and inner-size commands. No rendering or DB logic is added per card. |
| `src/app/style.rs` | Add only the derived constants in section 8. Existing numeric estimates remain unchanged. |
| `src/app/mod.rs` | Declare the new private module and re-export only types/functions needed by the binary entry point and `AppState` public contract. Remove the obsolete old `content_size` re-export if its signature is replaced; do not expose the whole sizing module. |

`WindowGeometry` must be `Copy` (in addition to equality/debug derives useful in tests) so boot can inspect position and size without cloning repository data. Its fields stay private. `WindowGeometryStore::restored` and `AppState` geometry accessors read only cached memory after boot.

The binary opens connections in this order: data directory → database path → timer connection/repository → settings connection/repository → `WindowGeometryStore` boot read → timezone → `AppState`. Any connection/schema/get failure maps through the existing `BootError::Storage`; no new boot-error variant is required.

## 3. Persistence record and read/write cadence

**R6 — Use one atomic, versioned settings value.** Use exactly this key and value contract:

- Key: `window.geometry`
- Canonical value: `v1,<inner_width>,<inner_height>,<outer_x>,<outer_y>`
- Units: logical egui points, matching `ViewportInfo` and `ViewportBuilder`.
- Example: `v1,640.5,480.25,-120,80`

A single row avoids mixed size/position generations from separate writes and needs no serializer dependency or SQL change. `v1` makes a future incompatible format explicit. Canonical output uses Rust's locale-independent finite `f32` formatting; negative positions are valid for multi-monitor layouts.

Validation rejects the complete record, rather than partially restoring it, when any of these conditions holds:

- Wrong version, wrong field count, or non-numeric field.
- Any non-finite number (`NaN`, positive/negative infinity).
- Inner width or height is zero or negative.
- Outer x or y is non-finite; zero and negative x/y are otherwise accepted.

**R7 — Read once at boot and write once on clean exit.** The cadence is mandatory:

| Moment | Storage behavior |
| --- | --- |
| Boot, before `run_native` | One `SettingsRepository::get("window.geometry")`; cache the decoded result. A storage error fails boot through `BootError::Storage`. |
| Initial viewport construction and first frame | No DB access; use the cached geometry and in-memory timer counts. |
| Ordinary frames and user resize/move | No DB reads or writes. Update only the latest in-memory geometry snapshot when valid rectangles are available. |
| Clean eframe shutdown | One `set("window.geometry", encoded)` if a valid snapshot exists. No snapshot means no write, preserving the prior record. |
| Crash/forced termination | No write is attempted or simulated. Changes since the previous clean exit are lost; the previous clean-exit record remains the restore source. |

Write-on-exit is chosen to satisfy the global decision, avoid resize/per-frame DB churn, and keep one atomic write. Crash recovery of the latest unsaved geometry is intentionally not provided.

If the exit write fails, print the `StorageError` to stderr and allow shutdown to continue. `on_exit` cannot propagate the error; the single-statement upsert leaves the prior valid record intact on failure. Do not add a modal error path during shutdown.

## 4. Launch restoration algorithm

**R8 — Apply restored size and position without a content-fit overwrite.** The launch sequence is fixed:

1. Decode the cached record before window creation.
2. Compute the initial inner size through `launch_size` with `screen = None`: use the restored inner size if valid, otherwise vertical content size. Apply the applicable floor even at this stage.
3. Start with `ViewportBuilder::default().with_title(...).with_resizable(true).with_inner_size(selected_size)`.
4. Add `.with_clamp_size_to_monitor_size(true)` so Windows does not rely on the default `false` native behavior while waiting for the first frame.
5. If valid restored geometry exists, add `.with_position(outer_x, outer_y)` using the saved outer top-left. If no valid record exists, do not set a position and retain platform default placement.
6. On the first `update`, read `input.viewport().monitor_size` exactly as the current implementation does. Do not substitute `screen_rect` or `inner_rect` for monitor dimensions.
7. If restored geometry exists, calculate the target by constraining that restored inner size with the current orientation and monitor. If no valid record exists, call `fit_window_to_content` for the launch fallback using current in-memory timer counts.
8. Send `ViewportCommand::MinInnerSize(effective_minimum)` first and `ViewportCommand::InnerSize(target)` second, then mark the one-shot guard complete. Later frames do not repeat either launch command.

The explicit first-frame clamp remains required even with native builder clamping; the builder option protects initial creation and the pure helper makes target behavior deterministic and testable. Monitor clamping covers both width and height. All comparisons use inner logical size against `monitor_size` in logical points; native decoration thickness is not added to the formulas.

Position is restored as saved, including negative coordinates. The size clamp must not rewrite position. No off-screen correction is introduced because `monitor_size` alone does not provide monitor origin or work-area information.

**R9 — Monitor cap is always last and wins over every floor.** For a proposed size `(w, h)`, orientation-specific base minimum `(min_w, min_h)`, and known monitor `(screen_w, screen_h)`:

```text
floored = (max(w, min_w), max(h, min_h))
target  = (min(floored_w, screen_w), min(floored_h, screen_h))
```

With `screen = None`, return `floored` and do not retry on later frames. The effective native minimum sent to egui is `(min(min_w, screen_w), min(min_h, screen_h))` when the monitor is known, otherwise the base minimum. This prevents a native minimum from defeating the mandatory tiny-screen cap.

Do not set an uncapped `min_inner_size` on the initial builder: before monitor data is available it could prevent the first-frame tiny-screen clamp. Initial builder size is already floored, and the first frame installs the effective native minimum before the user can interactively resize.

## 5. Content-fit formulas

**R10 — Preserve the larger-list contract.** For both orientations, `N = max(active_timer_count, stopped_timer_count)`, using the existing active running ∪ paused count and stopped count. This fits either main tab without adding per-tab sizing or changing the current larger-list behavior. The formulas run only for launch fallback or the future orientation-switch hook, not after timer actions.

Definitions, all from `style.rs`:

```text
CW  = CARD_WIDTH_TARGET
CH  = CARD_HEIGHT_ESTIMATE
G   = CARD_SPACING
HC  = WINDOW_HORIZONTAL_CHROME
VC  = WINDOW_VERTICAL_CHROME
EH  = EMPTY_LIST_HEIGHT
EW  = EMPTY_LIST_WIDTH

stack_height(0) = EH
stack_height(n) = n * CH + (n - 1) * G

row_width(0) = EW
row_width(n) = n * CW + (n - 1) * G
```

**R11 — Vertical fit formula.** Before floor/cap:

```text
vertical_width  = CW + HC
vertical_height = VC + stack_height(N)
vertical_raw    = (vertical_width, vertical_height)
```

Then apply section 4's floor followed by monitor cap. With the unchanged constants, existing expectations remain: empty `(560, 320)`, one card `(560, 392)`, two cards `(560, 612)`, and 100 cards without monitor `(560, 22172)`.

**R12 — Horizontal fit formula.** Before floor/cap:

```text
horizontal_width  = HC + row_width(N)
horizontal_height = CH + VC
horizontal_raw    = (horizontal_width, horizontal_height)
```

Then apply section 4's floor followed by monitor cap. Height is independent of timer count. With the unchanged constants and derived constants in section 8: empty `(560, 392)`, one card `(560, 392)`, two cards `(1092, 392)`, and three cards `(1624, 392)`. A 100-card row without a monitor is `(53228, 392)`.

The fixed horizontal height includes the same conservative non-list chrome allowance as vertical mode, including the existing creation-input allowance. Reusing `VC` avoids a new independently tuned estimate; overflow remains governed by scrolling and the accepted estimate-drift policy.

## 6. Resize guards

**R13 — Enforce mode minima through native viewport constraints.** Base minima combine the existing general floors with the new orientation guards:

| Orientation | Required card guard | Base minimum before monitor cap | Current numeric result |
| --- | --- | --- | --- |
| Vertical | inner width >= `CARD_WIDTH_TARGET`; general width/height floors still apply | `(max(MIN_WINDOW_WIDTH, VERTICAL_MIN_WINDOW_WIDTH), MIN_WINDOW_HEIGHT)` | `(520, 320)` |
| Horizontal | inner height >= `CARD_HEIGHT_ESTIMATE`; general width/height floors still apply | `(MIN_WINDOW_WIDTH, max(MIN_WINDOW_HEIGHT, HORIZONTAL_MIN_WINDOW_HEIGHT))` | `(480, 320)` |

The fit formulas include chrome; the literal card guards do not add chrome a second time. The existing general `320` height floor currently exceeds the horizontal card-height guard `208`, and both invariants must remain encoded rather than replacing the general floor.

The current app starts in `WindowOrientation::Vertical`, so Task 1 installs the vertical effective minimum on the first frame. Wave 5 must update the orientation before calling the reusable fit method; that method recomputes and sends the destination orientation's effective minimum and fitted inner size. Task 1 implements and tests both paths but does not expose a horizontal runtime switch.

## 7. Geometry capture and shutdown

**R14 — Cache viewport geometry without adding DB or repaint work.** During each `update`, read `ViewportInfo.inner_rect`, `outer_rect`, and `monitor_size` through one `ctx.input` closure. When both rectangles are available and validated, store a new in-memory `WindowGeometry` using:

- `inner_rect.size()` for inner width/height.
- `outer_rect.min` for outer x/y.
- The current orientation and monitor to constrain the cached inner size before it can be persisted.

Constraining the cached size is required even though launch commands are one-shot: it prevents a close immediately after the first frame from saving a pre-clamp oversize value. If either rectangle is absent or invalid, retain the previous valid snapshot. Do not request a repaint to obtain geometry and do not add another periodic repaint site.

Only inner size and outer position are saved. Minimized/maximized/fullscreen flags are not restored; an unavailable or zero-size minimized rectangle naturally fails validation and leaves the prior snapshot intact.

Implement the enabled-default-glow signature for eframe 0.31.1:

```rust
fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>)
```

`on_exit` uses only the cached snapshot, serializes it, and calls the store once. It must not attempt to read a `Context`, query SQLite for current geometry, or invoke content fitting. Clean close through the native title bar follows this same path; no separate close-button persistence path is added.

## 8. `style.rs` constants

**R15 — Add derived constants only; do not retune existing values.** Keep every existing style constant and numeric value unchanged, including `CARD_WIDTH_TARGET = 520`, `CARD_HEIGHT_ESTIMATE = 208`, `CARD_SPACING = 12`, `WINDOW_HORIZONTAL_CHROME = 40`, `WINDOW_FIXED_HEIGHT = 144`, both creation-input allowances `32 + 8`, `EMPTY_LIST_HEIGHT = 48`, and `MIN_WINDOW_WIDTH/HEIGHT = 480/320`.

Add exactly these constants:

| Constant | Definition | Effective value | Purpose |
| --- | --- | --- | --- |
| `WINDOW_VERTICAL_CHROME` | `WINDOW_FIXED_HEIGHT + INITIAL_TIME_INPUT_HEIGHT_ESTIMATE + INITIAL_TIME_ACTION_SPACING` | `184` | Shared fixed non-list vertical allowance; refactors the existing vertical sum without changing it. |
| `EMPTY_LIST_WIDTH` | `CARD_WIDTH_TARGET` | `520` | Horizontal empty-state allowance without a new magic number. |
| `VERTICAL_MIN_WINDOW_WIDTH` | `CARD_WIDTH_TARGET` | `520` | Required vertical card-width resize guard. |
| `HORIZONTAL_MIN_WINDOW_HEIGHT` | `CARD_HEIGHT_ESTIMATE` | `208` | Required horizontal card-height resize guard. |

Do not introduce independent numeric values for these aliases. Future visual changes must amend the governing spec and constants centrally; implementers must not tune formulas in `window_sizing.rs`.

## 9. UI, accessibility, API, and performance acceptance

**R16 — Preserve the existing UI contract.**

- Routing/navigation: no route or tab contract changes; tab switching never resizes.
- Responsive behavior: the main native viewport remains user-resizable; valid user geometry survives restart, minimum guards remain active, and known monitor dimensions cap both axes. No CSS/web breakpoints apply.
- Accessibility: no new widget, label, dialog, icon, focus order, or keyboard interaction is introduced. Native resize and move affordances remain available; existing egui/accesskit behavior is unchanged.
- API/integration: no network API or loading state exists. SQLite boot errors remain fatal through `BootError`; malformed geometry alone falls back silently; exit write errors go to stderr without blocking close.
- Performance: geometry capture is O(1) per frame; formulas are O(1) per launch/switch; there are zero per-frame DB operations, zero new timers/threads, and zero new repaint requests. The single existing running-only `request_repaint_after` site remains unchanged.
- Bundle/dependencies: no dependency or schema version change and no eframe `persistence` feature enablement.

## 10. Automated verification matrix

The implementer must encode these cases in the egui-free test modules. Exact values below are acceptance criteria, not examples that may be approximated.

| Verification ID | Requirement | Required test and expected result |
| --- | --- | --- |
| V1 | R6 | Codec round trip for fractional positive size and negative position preserves all four `f32` values and emits the canonical `v1` layout. |
| V2 | R6 | Decode rejects wrong version, too few/many fields, each non-numeric field, `NaN`, either infinity, zero/negative width, and zero/negative height; negative x/y remain valid. Every rejection returns no geometry. |
| V3 | R6, R7 | Store starts with no record, saves a valid geometry, and a store reconstructed from the same settings repository restores exactly it; a second save replaces rather than duplicates the one setting. |
| V4 | R7 | Cached-read test: changing the underlying setting after store construction does not change the value returned by the cached restore accessor. Wiring inspection confirms construction is the sole boot `get`. |
| V5 | R2, R8 | `launch_size` with valid restored `(700, 500)` and timer counts whose fallback differs returns `(700, 500)` with no monitor; content count does not overwrite restore. |
| V6 | R2, R8 | `launch_size` with no restored size returns the vertical fallback; invalid persisted text has the same fallback through the store/codec path. |
| V7 | R9, R13 | Restored vertical `(500, 300)` with no monitor becomes `(520, 320)`, proving restore is floored but not content-fitted. |
| V8 | R9 | Restored `(2000, 1200)` on monitor `(1920, 1080)` becomes `(1920, 1080)`; fallback content receives the same cap on both axes. |
| V9 | R9, R13 | A proposed `(500, 300)` on a `(400, 300)` monitor returns `(400, 300)` and its effective native minimum is also `(400, 300)`: cap wins over floor. |
| V10 | R4, R9 | With monitor `None`, the existing uncapped estimate and restored size remain uncapped and no retry path exists. Preserve the 100-card vertical height `22172`. |
| V11 | R10, R11, R15 | Vertical formula regressions: empty `(560,320)`, one `(560,392)`, two `(560,612)`, five `(560,1272)`, 100 `(560,22172)` without screen; `(100,0)` on `(800,900)` gives `(560,900)`; empty on `(400,300)` gives `(400,300)`. |
| V12 | R10, R12, R15 | Horizontal formula: empty and one `(560,392)`, two `(1092,392)`, three `(1624,392)`, 100 `(53228,392)` without screen; long row on `(800,900)` gives `(800,392)`; tiny `(400,300)` gives `(400,300)`. |
| V13 | R10 | For both orientations, `(active=1, stopped=3)` equals `(active=3, stopped=1)`, and `(active=5, stopped=2)` equals `(active=2, stopped=5)`. Height stays `392` for every horizontal count. |
| V14 | R13 | Vertical base minimum is `(520,320)` and constraining a smaller proposed size yields that minimum when no monitor is present. |
| V15 | R13 | Horizontal base minimum is `(480,320)`; the `HORIZONTAL_MIN_WINDOW_HEIGHT == CARD_HEIGHT_ESTIMATE` relationship is retained while the general `320` floor wins numerically. |
| V16 | R5, R14 | `window_geometry.rs` and `window_sizing.rs` contain no eframe/egui imports; all new public functions/methods have at most two parameters and sizing/geometry files remain within project line/depth limits. |
| V17 | R3, R8 | Shell wiring inspection: first-frame commands occur once; restored launch does not call content fit; fallback launch does; later actions and tab switches do not call fit or send `InnerSize`. |
| V18 | R7, R14 | Shutdown wiring inspection: `on_exit` performs at most one `set`, uses only cached valid geometry, does no read/fit/repaint, and reports write failure to stderr without panicking. |
| V19 | R15, R16 | Style and dependency inspection: only the four derived constants are added, all previous numeric values remain, no schema/dependency/persistence-feature change occurs, and repaint cadence is unchanged. |

## 11. Container gate

**V20 — Required implementation gate.** After `src/` changes, call `alpine-vm_vm_status`, then run exactly:

```sh
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Accept only exit code `0` with `ALL CHECKS PASSED` for fmt-check, check, test, and clippy. Host Cargo is not permitted. This 4.1a specification step does not run the implementation gate.

## 12. Operator checklist additions

Add these Task 1 checks to the consolidated operator verification report. Each starts as `PENDING`; container success must not mark them passed.

| Operator ID | Verification ID | Procedure | Expected result |
| --- | --- | --- | --- |
| OP-T1-01 | V21 (R1, R2, R8) | Launch, resize to a distinctly non-content-derived size, move the window to a recognizable position, close cleanly, and reopen on the same monitor/DPI. | Inner size and outer top-left return within normal OS/DPI rounding; the app does not fit height to timer count. |
| OP-T1-02 | V22 (R9) | A: with no saved geometry and enough timers to exceed screen height, launch. B: save geometry on a larger monitor/resolution, then reopen on a smaller one. | A opens with inner height <= monitor height. B restores no dimension larger than the current monitor, including when that monitor is smaller than the normal base minimum; the cap wins over the floor. |
| OP-T1-03 | V23 (R3) | After restoring a custom size, switch among Running/History/Settings and perform create, pause, resume, and stop actions. Wait through several running-timer ticks. | Window size stays unchanged in every case; no delayed auto-fit or resize fight occurs. |
| OP-T1-04 | V24 (R13) | On a monitor larger than the minima, drag the vertical window's width below one card and its height below the existing minimum. Repeat after restart. | Width cannot go below `520` logical points and height cannot go below `320`; guards survive restart. On a physically smaller monitor, the monitor cap takes precedence as specified. Horizontal runtime checking is deferred to Wave 5. |
| OP-T1-05 | V25 (R7 crash rule) | Cleanly save geometry A and reopen. Resize/move to geometry B, force-end the process without clean shutdown, then reopen. | Geometry A (clamped to the current monitor) is restored, not unsaved B; the settings row remains readable and no partial geometry is produced. |

## 13. 4.5a traceability and completion criteria

Task 1 front-end verification must report PASS/FAIL against R1–R16 and V1–V25 individually, cite the relevant source/test lines, distinguish automated evidence from operator-pending evidence, and flag any implementer change to module boundaries, formulas, persistence cadence, style values, or Wave 5 scope as a specification deviation.

Implementation is specification-complete only when:

1. Restored valid geometry wins over content count, with position restored and both axes monitor-clamped.
2. Missing/corrupt geometry alone uses the preserved vertical content fallback.
3. The two orientation formulas and effective minima match the exact equations and values above.
4. Clean exit writes one versioned record; crash semantics match section 3.
5. No post-launch action auto-fits the window and no Wave 5 UI switch/rendering work is included.
6. V1–V19 automated/static checks and V20 gate pass; V21–V25 are explicitly recorded for operator execution.
