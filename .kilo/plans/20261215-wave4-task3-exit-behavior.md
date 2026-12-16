# Task 3 Implementation Plan — Exit Behavior Setting (Data + Logic)

> **Workflow step:** 4.1b (Analysis & Planning) for Task 3 of Wave 4.
> **Source TODO:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md`, Task 3 ONLY.
> **Normative front-end spec (MUST implement R1–R22, V1–V28, OP-T3-1..10):**
> `.kilo/plans/20261215-wave4-task3-exit-behavior-frontend-spec.md`.
> **Global plan / decision:** `.kilo/plans/20261215-wave4-persistence-recovery.md`, decision D3.
> **Branch:** `feat/wave4-persistence-recovery` (already created by steps 2–3 of the Critical Workflow; version already 0.3.0).
> **Status:** planning-only. No `src/` change, no gate run, no commit is performed by this document.

---

## 1. Scope

Implement the exit-behavior setting storage + logic:

- Four options stored under the SQLite `settings` key `exit.behavior` via the existing `SettingsRepository`:
  1. `close` — do nothing (close directly)
  2. `notify` — notify before close (confirm dialog) — **default**
  3. `pause_all` — pause all RUNNING timers, then close
  4. `stop_all` — stop all RUNNING timers, then close
- Close interception in the egui shell per the exact spec matrix (R4), using the pinned egui 0.31.1 native-close protocol (R5).
- Default `notify` materialized in storage at boot (R2); no Settings-tab UI (Wave 5).

**Out of scope (do NOT do):** Tasks 1/2/4 work; Settings-tab controls; portable settings file; new dependencies; schema/SQL/`SCHEMA_VERSION` changes; system-tray/shutdown hooks; new `TabAction`/`DebounceAction` variants; any TODO-file edit.

---

## 2. Verified baseline (read 2026-12-16, branch state as recorded)

Current file line counts (verified by reading the files):

| File | Lines | Touched by this plan | Projected |
|---|---|---|---|
| `src/app/tempus_deck_app.rs` | 159 | yes | ~180 |
| `src/app/tempus_deck_app/recovery.rs` | 51 | no | 51 |
| `src/app/tempus_deck_app/window.rs` | 95 | no | 95 |
| `src/app/app_state.rs` | 193 | yes | ~198 |
| `src/app/app_state_sources.rs` | 16 | yes | ~19 |
| `src/app/app_state_test_helpers.rs` | 51 | yes | ~60 |
| `src/app/main.rs` (`src/main.rs`) | 95 | yes | ~104 |
| `src/app/action_drain.rs` | 185 | yes (test decl only) | ~189 |
| `src/app/debounce.rs` | 160 | yes | ~186 |
| `src/app/style.rs` | 124 | yes | ~128 |
| `src/app/mod.rs` | 53 | yes | ~62 |
| `src/app/window_geometry.rs` | 127 | no (precedent only) | — |
| `src/app/checkpoint_store.rs` | 125 | no (precedent only) | — |
| `src/app/action_drain_pause_all_test_helpers.rs` | 92 | yes | ~98 |
| `src/app/action_drain_history_tests.rs` | 170 | yes | ~176 |
| `src/app/action_drain_repaint_test_helpers.rs` | 112 | yes | ~118 |

`AppStateSources` construction sites that must gain the new field (verified via grep): `main.rs:72`, `app_state_test_helpers.rs:35`, `action_drain_pause_all_test_helpers.rs:21`, `action_drain_history_tests.rs:21`, `action_drain_repaint_test_helpers.rs:23`.

Key existing facts the implementer relies on:

- `TempusDeckApp::with_state(creation_context, app_state)` is 2-arg (R3): reads `app_state.stale_crash_checkpoint_exists()` before moving the state (tempus_deck_app.rs:51).
- Shell `update()` current order: sizing → geometry capture → `Vec::new()` → `now_unix()` → CentralPanel tabs → info windows → History modal → crash modal → `drain_actions` → `save_checkpoint_after_drain(now)` → immediate repaint iff accepted → RUNNING-only 250 ms cadence.
- `on_exit` (tempus_deck_app.rs:151) = `clear_checkpoint_on_exit()` then geometry write. **Never call `on_exit` manually; never add a second clear site (R14).**
- `ActionDrain` (action_drain.rs) already handles `TabAction::Apply` with per-action drain-time `now_unix()`, persisted transition, canonical reload, info-window sync, accepted-change classification, and per-action rollback-and-continue on stale/failed transitions (R12). **No dispatcher change.**
- `DebounceClock` pattern for global gates: private `Option<Instant>` field, `None` in BOTH `new()` and `#[cfg(test)] with_now_fn()`, `allow_*` via `is_none_or(|last| self.gate_open(last))`, `mark_*_used` via `(self.now_fn)()`.
- egui 0.31.1 close protocol (verified against docs): `ctx.input(|input| input.viewport().close_requested())` returns true when the root viewport was told to close; the app exits after that frame unless `egui::ViewportCommand::CancelClose` is sent; a later programmatic close is `ctx.send_viewport_cmd(egui::ViewportCommand::Close)`.
- `egui::Modal::new(Id).show(ctx, |ui| ...)` returns a response with `.should_close()` (Escape-while-topmost / backdrop click). Existing precedent: `crash_recovery_dialog.rs`, `history_restore_dialog.rs`.
- Boot chain in `main.rs::boot_app_state` (lines 57–79) currently: data dir → db path → timer repo → settings repo → `WindowGeometryStore` → checkpoint repo → `CheckpointStore::new(repo, now_unix())` → timezone → `AppStateSources` → `AppState::new`.
- `SettingsRepository` (`persistence/settings_repository.rs`): `get(&self, key) -> Result<Option<String>, StorageError>`, `set(&mut self, key, value) -> Result<(), StorageError>`. Reuse unchanged.
- Store precedent (`window_geometry.rs`): store owns `SettingsRepository` privately; boot `get` in `new`; tests (child `#[path]` module) access the private `repository` field and reconstruct by moving it back into `new`.

---

## 3. Decisions pinned by the spec (implementer MUST follow; no open choices)

1. **Ownership (R18):** `AppState` privately owns `ExitBehaviorStore`. The shell owns `exit_behavior: ExitBehavior` (copied once in `with_state`), `ExitConfirmDialogState`, `allowed_to_close: bool`, `close_after_drain: bool`. The shell never touches `SettingsRepository`.
2. **Persistence cadence (R2):** exactly ONE boot `get` in store construction. Valid row → cached, NO write. Missing/malformed row → cached `Notify` + exactly ONE canonical `notify` upsert through `save`. Failures propagate to boot (`BootError::Storage`); malformed text is not a storage failure. Zero per-frame setting DB access. Persist ALWAYS via the boot default materialization (the spec pins this: R2 + §2 decision 2 make the default persisted before the window opens).
3. **Boot order (R3):** second, independent `SettingsRepository` connection opened AFTER the `WindowGeometryStore` boot read and BEFORE the checkpoint connection. Do not share/refactor connections.
4. **Decision matrix (R4):** pure function `(ExitBehavior, has_running_timers) -> ExitDirective`; zero RUNNING timers ⇒ `CloseDirectly` for every option; the setting applies ONLY to the native close path.
5. **Native protocol (R5):** `CancelClose` sent exactly once per intercepted request; `allowed_to_close = true` before sending the programmatic `Close` so the same interception does not cancel it.
6. **Action-before-exit ordering (R13):** interception happens at step 2 (before the display `now`), the drain runs at step 6, and the deferred `Close` command is step 10 — after both existing repaint sites. `on_exit` runs unchanged afterwards.
7. **Gates (R9):** two NEW independent 300 ms global gates `exit_close_last_used` / `exit_cancel_last_used`; Escape/backdrop dismissal is NOT debounced; no new `DebounceAction` variant, no sentinel id.
8. **Style (R6):** exactly one new token `EXIT_CONFIRM_DIALOG_SPACING: f32 = 8.0`.
9. **Tests:** the 7 + 5 + 3 + 2 named scenarios of R19/R20; existing test files stay unchanged except the three fixture modules that must gain the DTO field.

---

## 4. Junior developer restrictions (50% restriction — read first)

You have NO authority over scope, architecture, or unrelated files. Explicitly forbidden:

1. Do NOT create, edit, or rename any TODO file; do not mark Task 3 done.
2. Do NOT touch: `tabs.rs`, `timer_card.rs`, `pause_all_button.rs`, `crash_recovery_dialog*.rs`, `tempus_deck_app/recovery.rs`, `tempus_deck_app/window.rs`, `history_restore_dialog*.rs`, `app_state/checkpointing.rs`, `app_state/geometry.rs`, `app_state/history_removals.rs`, `checkpoint_store*.rs`, `window_geometry*.rs`, `window_sizing*.rs`, `info_window*.rs`, `initial_time_*.rs`, `boot_error.rs`, anything in `domain/`, `persistence/`, `time/`, `Cargo.toml`, `Cargo.lock`, docker/compose/scripts files. (Exception: the THREE fixture functions in `action_drain_pause_all_test_helpers.rs`, `action_drain_history_tests.rs`, `action_drain_repaint_test_helpers.rs` gain the new DTO field only.)
3. Do NOT add a new `TabAction` or `DebounceAction` variant, a new style token beyond R6's, a new dependency, a SQL statement, or a `settings/` module.
4. Do NOT add any repaint call site, clock read, thread, or per-frame DB access.
5. Do NOT modify `on_exit`, `recovery.rs`, or any checkpoint clear/save call site.
6. Do NOT push, create PRs, or touch other branches/remotes. Commits are local `git add` + `git commit` only (push happens at Step 5 of the wave workflow, not here).
7. Do NOT delete/comment out code, compress unrelated code to fit caps, or widen visibility beyond what this plan states. If a 200-line cap or a 50-line method cap cannot be met as specified, STOP and report to the caller (spec R18 stop rule) — do not improvise.
8. No commented-out code, no `#[allow(...)]` attributes, no `unsafe`, no comments explaining obvious code (self-documenting rule).
9. If any instruction below is ambiguous or conflicts with the 4.1a spec, STOP and ask the caller. The 4.1a spec wins over this plan where they differ.

---

## 5. Implementation steps (execute in order)

### Step 1 — Create `src/app/exit_behavior.rs` (new, ~110 lines, egui-free)

File responsibilities (spec §3.1): enum + codec + pure directive + store + test declaration. No eframe/egui import, no clock access.

Content sketch (exact names, signatures, visibility):

```rust
//! egui-free exit-behavior setting: the canonical four-variant enum, the pure
//! close directive and the boot-owned store over `SettingsRepository`. One
//! boot `get`; a missing/malformed row selects and persists the canonical
//! default; every later read is cached memory. No egui import, no clock.

use crate::persistence::{SettingsRepository, StorageError};

const EXIT_BEHAVIOR_KEY: &str = "exit.behavior";

/// Persisted exit-behavior option (spec §3.2). `Copy` so the shell caches it
/// by value in `with_state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitBehavior {
    Close,
    Notify,
    PauseAll,
    StopAll,
}

impl Default for ExitBehavior {
    fn default() -> Self {
        ExitBehavior::Notify
    }
}
```

`impl ExitBehavior` — exactly three crate-visible methods:

```rust
impl ExitBehavior {
    /// Strict canonical parser: no trimming, no case folding (R1).
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "close" => Some(Self::Close),
            "notify" => Some(Self::Notify),
            "pause_all" => Some(Self::PauseAll),
            "stop_all" => Some(Self::StopAll),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Notify => "notify",
            Self::PauseAll => "pause_all",
            Self::StopAll => "stop_all",
        }
    }

    /// The only option/running decision table used by the shell (R4).
    pub(crate) fn close_directive(self, has_running_timers: bool) -> ExitDirective {
        if !has_running_timers {
            return ExitDirective::CloseDirectly;
        }
        match self {
            Self::Close => ExitDirective::CloseDirectly,
            Self::Notify => ExitDirective::ShowConfirmation,
            Self::PauseAll => ExitDirective::PauseRunningAndClose,
            Self::StopAll => ExitDirective::StopRunningAndClose,
        }
    }
}
```

Directive enum (derive `Clone, Copy, Debug, PartialEq, Eq`, all `pub(crate)`):

```rust
pub(crate) enum ExitDirective {
    CloseDirectly,
    ShowConfirmation,
    PauseRunningAndClose,
    StopRunningAndClose,
}
```

Store (spec §3.3 — private fields exactly `repository` + `behavior`):

```rust
pub struct ExitBehaviorStore {
    repository: SettingsRepository,
    behavior: ExitBehavior,
}

impl ExitBehaviorStore {
    /// Exactly one boot `get` (R2). A valid row wins without a write; a
    /// missing/malformed row selects the default and writes one canonical
    /// row through `save` before the window opens. Storage failures
    /// propagate to boot.
    pub fn new(repository: SettingsRepository) -> Result<Self, StorageError> {
        let stored = repository.get(EXIT_BEHAVIOR_KEY)?;
        let parsed = stored.as_deref().and_then(ExitBehavior::parse);
        let mut store = Self {
            repository,
            behavior: parsed.unwrap_or_default(),
        };
        if parsed.is_none() {
            store.save(ExitBehavior::default())?;
        }
        Ok(store)
    }

    /// Cached `Copy` value; never queries SQLite (R2).
    pub(crate) fn behavior(&self) -> ExitBehavior {
        self.behavior
    }

    /// One repository upsert; the cache updates ONLY after success (§3.3).
    /// Boot default materialization uses this; Wave 5 UI will call it later.
    pub(crate) fn save(&mut self, behavior: ExitBehavior) -> Result<(), StorageError> {
        self.repository.set(EXIT_BEHAVIOR_KEY, behavior.as_str())?;
        self.behavior = behavior;
        Ok(())
    }
}
```

Bottom of the file — test module declaration (the `#[path]` child can access the private `repository`/`EXIT_BEHAVIOR_KEY`):

```rust
#[cfg(test)]
#[path = "exit_behavior_tests.rs"]
mod tests;
```

### Step 2 — Create `src/app/exit_behavior_tests.rs` (new, ≤200 lines)

Header:

```rust
//! Egui-free exit-behavior tests (compiled via `#[path]` from
//! `exit_behavior.rs`, spec R19): real in-memory SQLite, no egui context.
//! The child module accesses the parent-private repository/key/codec
//! details, following the `WindowGeometryStore` precedent.

use rusqlite::Connection;

use super::*;

fn in_memory_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}
```

(`SettingsRepository` and `StorageError` are reachable via `super::*` since the parent imports them.)

Seven tests with EXACTLY these names (spec R19):

1. **`default_and_codec_are_exact`** — assert `ExitBehavior::default() == ExitBehavior::Notify`; then loop over a const array `[(ExitBehavior::Close, "close"), (ExitBehavior::Notify, "notify"), (ExitBehavior::PauseAll, "pause_all"), (ExitBehavior::StopAll, "stop_all")]` asserting `behavior.as_str() == text` and `ExitBehavior::parse(text) == Some(behavior)`.
2. **`parse_rejects_noncanonical_values`** — assert `ExitBehavior::parse` returns `None` for: `""`, `"unknown"`, `"Notify"`, `"NOTIFY"`, `"notify "`, `" notify"`, `"notify\n"`, `"pause-all"`.
3. **`close_directive_covers_running_and_no_running_matrix`** — loop the same 4-variant array twice: once with `has_running_timers = true` asserting the variant-named directive (`Close`→`CloseDirectly`, `Notify`→`ShowConfirmation`, `PauseAll`→`PauseRunningAndClose`, `StopAll`→`StopRunningAndClose`), once with `false` asserting `CloseDirectly` for all four (R4 full 4×2 matrix).
4. **`missing_row_persists_notify_and_survives_reconstruction`** — construct the store from `in_memory_settings()`; assert `store.behavior() == ExitBehavior::Notify`; destructure `let ExitBehaviorStore { repository, .. } = store;` and assert `repository.get(EXIT_BEHAVIOR_KEY).unwrap() == Some("notify".to_string())`; reconstruct `ExitBehaviorStore::new(repository).unwrap()` and assert `behavior() == Notify`.
5. **`malformed_row_falls_back_and_rewrites_notify`** — seed `settings.set(EXIT_BEHAVIOR_KEY, "Notify").unwrap()` (mixed case); construct; assert cached `Notify`; destructure and assert the row is exactly `"notify"`; reconstruct and assert `Notify` again.
6. **`every_option_save_reconstruct_round_trip`** — loop the 4-variant array: fresh store per variant, `store.save(behavior).unwrap()`, destructure, assert the row text equals `behavior.as_str()`, reconstruct, assert `behavior() == behavior`.
7. **`behavior_is_cached_after_boot_read`** — seed `"close"`, construct; then mutate the repository DIRECTLY on the store (`store.repository.set(EXIT_BEHAVIOR_KEY, "pause_all").unwrap()`); assert `store.behavior()` is still `Close`; destructure, reconstruct, and assert the reconstructed store reports `PauseAll` (cache isolation per R2).

Every test/helper ≤50 lines; file ≤200 lines. Use the shared array + loops to stay compact.

### Step 3 — Boot wiring: `AppStateSources`, AppState child, `AppState`, `main.rs`, `app/mod.rs`

**3a. `src/app/app_state_sources.rs`** (16 → ~19 lines):
- Add import: `use super::exit_behavior::ExitBehaviorStore;`
- Add field to the DTO, in boot-chain order (after `window_geometry_store`, before `checkpoint_store`):

```rust
    pub exit_behavior_store: ExitBehaviorStore,
```

No logic, no tests (spec §3.1).

**3b. Create `src/app/app_state/exit_behavior.rs`** (new, ~13 lines — spec §3.1: private child exposing ONLY the cached accessor):

```rust
//! Private `AppState` child for the exit-behavior store (spec 3.3): exposes
//! only the cached boot behavior. No repository access beyond the store.

use super::super::exit_behavior::ExitBehavior;
use super::AppState;

impl AppState {
    /// Cached boot read; never queries SQLite after construction (R2/R3).
    pub(crate) fn exit_behavior(&self) -> ExitBehavior {
        self.exit_behavior_store.behavior()
    }
}
```

(Path note: `use super::super::exit_behavior::ExitBehavior;` reaches `app::exit_behavior` from `app::app_state::exit_behavior`; alternatively `use crate::app::exit_behavior::ExitBehavior;` — use the `crate::` form, it matches the existing `crate::app::...` style in `app_state/` children.)

**3c. `src/app/app_state.rs`** (193 → ~198):
- Add `mod exit_behavior;` to the child-module declaration block (alphabetically first, above `mod checkpointing;`).
- Add import: `use super::exit_behavior::ExitBehaviorStore;` (place beside the existing `use super::checkpoint_store::CheckpointStore;`).
- Add private struct field after `checkpoint_store: CheckpointStore,`:

```rust
    exit_behavior_store: ExitBehaviorStore,
```

- Initialize in `AppState::new` after `checkpoint_store: sources.checkpoint_store,`:

```rust
            exit_behavior_store: sources.exit_behavior_store,
```

- Add NO close logic, NO test-module declaration (spec §3.1).

**3d. `src/main.rs`** (95 → ~104):
- Extend the `tempusdeck::app::{...}` use with `ExitBehaviorStore` (alphabetical position among the existing names).
- In `boot_app_state`, insert AFTER `let window_geometry_store = WindowGeometryStore::new(settings_repository)?;` and BEFORE the checkpoint connection (exact R3 order — second independent settings connection):

```rust
    let exit_settings_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let exit_settings_repository = SettingsRepository::new(exit_settings_connection)?;
    let exit_behavior_store = ExitBehaviorStore::new(exit_settings_repository)?;
```

- Add `exit_behavior_store,` to the `AppStateSources { ... }` literal in `Ok(AppState::new(...))`.
- Update the `boot_app_state` doc comment chain text to include "→ second settings connection/repository → exit-behavior store (its single boot read/default write)" between the geometry store and the checkpoint store.
- `with_state` stays TWO-arg; no other change (R3).

**3e. `src/app/mod.rs`** (53 → ~62):
- Add private module declarations (alphabetical): `mod exit_behavior;`, `mod exit_confirm_dialog;`, `mod exit_confirm_dialog_state;` (the latter two are created in Step 6/8; add all three now to avoid a second edit — they must exist before the gate, so create the files first if you add the declarations now; otherwise add these three lines during Step 8. Pick ONE ordering: declare all three here AFTER creating the files in Steps 6/8 — i.e., perform this edit as part of Step 8).

> Plan ordering note: the `mod.rs` edit for `exit_behavior` may be done now; the two dialog module declarations must be added in Step 8 together with their files so the crate never fails to compile between steps.

- Add the single new re-export (only boot-required item, spec §3.1):

```rust
pub use exit_behavior::ExitBehaviorStore;
```

Do NOT re-export `ExitBehavior`, `ExitDirective`, the dialog modules, or the shell child (R18/V21).

### Step 4 — Fixture updates (five DTO sites)

**4a. `src/app/app_state_test_helpers.rs`** (51 → ~60):
- Add import beside `use crate::app::CheckpointStore;`: `use crate::app::ExitBehaviorStore;` (uses the new `pub` re-export).
- Add helper beside `in_memory_checkpoint_store()`:

```rust
/// Default in-memory exit store on a settings connection SEPARATE from the
/// geometry store's (spec 3.1); every fixture boots with the persisted
/// default `notify`.
pub(super) fn in_memory_exit_behavior_store() -> ExitBehaviorStore {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    ExitBehaviorStore::new(settings).unwrap()
}
```

- Add the field to `sources()`'s `AppStateSources` literal:

```rust
        exit_behavior_store: in_memory_exit_behavior_store(),
```

**4b. `src/app/action_drain_pause_all_test_helpers.rs`** `local_sources` (92 → ~98): add one line before the literal — `let exit_settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();` — add import `use crate::app::ExitBehaviorStore;`, and add the field `exit_behavior_store: ExitBehaviorStore::new(exit_settings).unwrap(),`.

**4c. `src/app/action_drain_history_tests.rs`** `local_sources` (170 → ~176): identical two-line change (it is a private `fn` there; same imports needed — `use crate::app::ExitBehaviorStore;`).

**4d. `src/app/action_drain_repaint_test_helpers.rs`** `local_sources` (112 → ~118): identical two-line change.

**4e. `src/main.rs`** — already covered in Step 3d.

No test behavior changes: no fixture performs close behavior as an AppState constructor side effect (spec R20 last paragraph); the stores construct from empty settings and only the store itself writes the default `notify` row inside its own connection.

### Step 5 — Create `src/app/exit_confirm_dialog_state.rs` (new, ~62 lines) + tests

Egui-free shell-session state (spec §3.4). `#[derive(Default)]` struct with private `open: bool` and `pending_cancel_focus: bool` ONLY. Methods exactly:

```rust
impl ExitConfirmDialogState {
    /// Idempotent open (R5/R8): a repeated request while open returns false
    /// WITHOUT rearming focus; a closed-to-open transition opens and arms
    /// exactly one Cancel-focus request.
    pub fn open(&mut self) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.pending_cancel_focus = true;
        true
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// True once per closed-to-open transition, then false until the next
    /// open (R8: focus exactly once, never per frame).
    pub fn take_cancel_focus_request(&mut self) -> bool {
        let requested = self.pending_cancel_focus;
        self.pending_cancel_focus = false;
        requested
    }

    /// One-shot Close grant (R7): closes, clears pending focus, grants once;
    /// a closed dialog grants nothing.
    pub fn confirm_close(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.dismiss();
        true
    }

    /// Closes and clears pending focus WITHOUT granting Close (R8).
    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending_cancel_focus = false;
    }
}
```

Module doc comment states: no timer, repository, egui, native-frame, or behavior-storage dependency; the state is reusable per opening (not once-per-process) — only the focus and confirmation grants are one-shot per closed-to-open transition.

Bottom declaration:

```rust
#[cfg(test)]
#[path = "exit_confirm_dialog_state_tests.rs"]
mod tests;
```

**Create `src/app/exit_confirm_dialog_state_tests.rs`** (new, ~120 lines). Five tests with EXACTLY these scenario contents (spec R20 items 1–5; exact test names pinned here):

1. `default_state_is_closed_without_grants_or_focus` — `ExitConfirmDialogState::default()`: `is_open() == false`; `confirm_close()` returns false; `take_cancel_focus_request()` returns false.
2. `first_open_arms_one_cancel_focus_and_repeated_open_is_idempotent` — first `open()` returns true and exactly one `take_cancel_focus_request()` is true (second call false); a second `open()` while open returns false and does NOT rearm focus (next `take_cancel_focus_request()` still false).
3. `confirm_close_grants_exactly_once_and_closes` — open, then first `confirm_close()` returns true and `is_open()` becomes false with the pending focus cleared (subsequent `take_cancel_focus_request()` false); a second `confirm_close()` returns false.
4. `dismiss_closes_without_close_grant_and_clears_focus` — open, `dismiss()`, assert `is_open() == false`, `take_cancel_focus_request() == false`, and `confirm_close() == false` afterwards.
5. `reopen_after_dismissal_arms_a_fresh_cancel_focus` — open → dismiss → `open()` returns true again and produces exactly one new Cancel-focus request (proves reusable-per-open, not once-per-process).

No egui, no fixtures with repositories needed.

### Step 6 — Debounce gates in `src/app/debounce.rs` (160 → ~186)

- Add two private fields beside the crash gates: `exit_close_last_used: Option<Instant>` and `exit_cancel_last_used: Option<Instant>`.
- Initialize BOTH to `None` in `new()` AND in `with_now_fn()` (the existing test constructor — both initializers must change).
- Add four methods beside the crash-gate methods (same pattern, reuse `gate_open`):

```rust
    /// `true` while the exit modal's `Close` button may be clicked again
    /// (independent global 300 ms gate; Task 3 spec R9).
    pub fn allow_exit_close(&self) -> bool {
        self.exit_close_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_exit_close_used(&mut self) {
        self.exit_close_last_used = Some((self.now_fn)());
    }

    /// `true` while the exit modal's `Cancel` button may be clicked again
    /// (independent of `allow_exit_close`; Task 3 spec R9).
    pub fn allow_exit_cancel(&self) -> bool {
        self.exit_cancel_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_exit_cancel_used(&mut self) {
        self.exit_cancel_last_used = Some((self.now_fn)());
    }
```

- No new `DebounceAction` variant; no sentinel timer id; no other gate touched (R9).
- Update the module doc comment's gate inventory with the two exit gates.

- Add the second extra test module declaration at the bottom:

```rust
#[cfg(test)]
#[path = "debounce_exit_tests.rs"]
mod exit_tests;
```

(`debounce_tests.rs` and `debounce_crash_recovery_tests.rs` stay UNCHANGED — spec R18.)

**Create `src/app/debounce_exit_tests.rs`** (new, ~115 lines): copy the local fake-clock fixture pattern from `debounce_crash_recovery_tests.rs` (`fake_clock()` returning `(DebounceClock, Rc<Cell<Instant>>)` and `advance(millis)` — re-declared locally; the existing test files stay frozen). Three tests:

6. `exit_close_gate_has_the_same_300ms_window` — mark, advance 299 → closed; advance 1 more → open.
7. `exit_cancel_gate_has_the_same_300ms_window` — same boundary for the Cancel gate.
8. `exit_gates_are_independent_of_each_other_and_every_existing_gate` — a marker array of all TEN pre-existing marks (`mark_used(1, Transition(Pause))`, `mark_used(1, OpenInfo)`, `mark_used(1, SaveDetails)`, `mark_used(1, RemoveHistoryTimer)`, `mark_creation_used`, `mark_history_restore_prompt_used`, `mark_history_restore_used`, `mark_pause_all_used`, `mark_crash_restore_used`, `mark_crash_pause_all_used`); for each: fresh clock, apply the mark, assert BOTH `allow_exit_close()` and `allow_exit_cancel()` still true. Then the reverse direction: a clock with only `mark_exit_close_used` leaves all ten existing allows open AND `allow_exit_cancel()` open; same for `mark_exit_cancel_used` (closure-array/helpers to respect line limits, per spec R20 item 8).

### Step 7 — Style token in `src/app/style.rs` (124 → ~128)

Add ONE constant beside `CRASH_RECOVERY_DIALOG_SPACING`:

```rust
/// Vertical gap between the exit-confirmation modal's question and its
/// Close/Cancel row (Wave 4 Task 3 spec R6).
pub const EXIT_CONFIRM_DIALOG_SPACING: f32 = 8.0;
```

No other visual/sizing value changes (R6/V8).

### Step 8 — Renderer + remaining `mod.rs` declarations

**8a. Create `src/app/exit_confirm_dialog.rs`** (new, ~85 lines). Thin real `egui::Modal` renderer (spec §3.4/R6/R7/R8/R9). Sends NO viewport command; mutates NO timer/repository; returns a boolean Close-confirmed result.

```rust
//! Thin real `egui::Modal` renderer for the exit-confirmation dialog
//! (Task 3, R6–R9): exact two Body labels, Close→Cancel wrapping row,
//! one-shot Cancel focus, independent 300 ms gates and backdrop/Escape
//! dismissal. Returns whether Close was granted; it sends no viewport
//! command and mutates no timer or repository.

use eframe::egui;

use super::debounce::DebounceClock;
use super::exit_confirm_dialog_state::ExitConfirmDialogState;
use super::style;

pub struct ExitConfirmDialogView<'a> {
    pub state: &'a mut ExitConfirmDialogState,
    pub debounce: &'a mut DebounceClock,
}

impl ExitConfirmDialogView<'_> {
    /// True ONLY when an enabled Close click produced a true one-shot
    /// `confirm_close()` grant (§3.4). Dismissal precedence (R8): Close
    /// first, otherwise Cancel, otherwise `should_close()`.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut close_confirmed = false;
        let modal_response = egui::Modal::new(egui::Id::new("exit_confirm_close")).show(ctx, |modal_ui| {
            close_confirmed = self.render_content(modal_ui);
        });
        let dismissed_by_backdrop = modal_response.should_close();
        if close_confirmed {
            return true;
        }
        if dismissed_by_backdrop {
            self.state.dismiss();
        }
        close_confirmed
    }

    /// Fixed content order (R6): two Body labels, the style-token gap, ONE
    /// `horizontal_wrapped` row — full-word `Close` first, then `Cancel`.
    fn render_content(&mut self, modal_ui: &mut egui::Ui) -> bool {
        modal_ui.label("Timers are still running.");
        modal_ui.label("Close TempusDeck?");
        modal_ui.add_space(style::EXIT_CONFIRM_DIALOG_SPACING);
        let mut close_confirmed = false;
        modal_ui.horizontal_wrapped(|row| {
            self.render_close_button(row, &mut close_confirmed);
            self.render_cancel_button(row);
        });
        close_confirmed
    }
    ...
}
```

(Copy the borrow-shape carefully: the `show` closure mutably borrows `self` and writes the local `close_confirmed`; `render_content` returns the grant so the outer body can read it after the modal response exists.)

Button renderers — mandatory allow → `add_enabled` → mark → confirm/dismiss order (R7/R9):

```rust
    fn render_close_button(&mut self, row: &mut egui::Ui, close_confirmed: &mut bool) {
        let enabled = self.debounce.allow_exit_close();
        let response = row.add_enabled(enabled, egui::Button::new("Close"));
        if response.clicked() {
            self.debounce.mark_exit_close_used();
            if self.state.confirm_close() {
                *close_confirmed = true;
            }
        }
    }

    fn render_cancel_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_exit_cancel();
        let response = row.add_enabled(enabled, egui::Button::new("Cancel"));
        if self.state.take_cancel_focus_request() {
            response.request_focus();
        }
        if response.clicked() {
            self.debounce.mark_exit_cancel_used();
            self.state.dismiss();
        }
    }
```

- Exact Modal id `exit_confirm_close`; default centered foreground area, popup frame, input-blocking backdrop; NO title/close-icon/fixed size/extra content (R6).
- `Cancel` gets the one-shot initial focus via `take_cancel_focus_request()` (R8) — mirrors `history_restore_dialog.rs::render_no_button`.
- Escape/backdrop: `should_close()` owns both; no separate Escape handling, no debounce mark (R8/R9).
- Untested renderer by design (§8); declare nothing.

**8b. `src/app/mod.rs`** — now add the two remaining private declarations (alphabetical, alongside those from Step 3e): `mod exit_confirm_dialog;`, `mod exit_confirm_dialog_state;` (and `mod exit_behavior;` if not already added). Final `mod.rs` additions are exactly those three `mod` lines + the one `pub use`.

### Step 9 — Shell child `src/app/tempus_deck_app/exit.rs` (new, ~115 lines)

Private `impl TempusDeckApp` child (spec §3.1: native close interception, RUNNING-id Apply queueing, exit-modal presentation, post-drain authorized Close). Header imports:

```rust
use eframe::egui;

use super::super::exit_behavior::ExitDirective;
use super::super::exit_confirm_dialog::ExitConfirmDialogView;
use super::super::tabs::TabAction;
use super::TempusDeckApp;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;
```

Methods (all `pub(super)` or private, in this order):

```rust
impl TempusDeckApp {
    /// R13 step 2: native close interception BEFORE the display `now` read.
    /// `allowed_to_close` is the official confirm-exit guard (R5): once true,
    /// a resulting native close request is not cancelled.
    pub(super) fn handle_close_request(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<TabAction>,
    ) {
        if self.allowed_to_close {
            return;
        }
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if !close_requested {
            return;
        }
        self.apply_close_directive(ctx, actions);
    }

    /// The R4 matrix applied with the request-time in-memory RUNNING slice.
    fn apply_close_directive(&mut self, ctx: &egui::Context, actions: &mut Vec<TabAction>) {
        let directive = self
            .exit_behavior
            .close_directive(self.app_state.has_running_timers());
        match directive {
            ExitDirective::CloseDirectly => {}
            ExitDirective::ShowConfirmation => self.confirm_or_reopen(ctx),
            ExitDirective::PauseRunningAndClose => {
                self.cancel_and_prepare_automatic_close(ctx);
                self.queue_running_batch(actions, TimerAction::Pause);
            }
            ExitDirective::StopRunningAndClose => {
                self.cancel_and_prepare_automatic_close(ctx);
                self.queue_running_batch(actions, TimerAction::Stop);
            }
        }
    }

    /// Notify path: cancel THIS native close once; `open()` is idempotent, so
    /// a repeated close while the dialog is open cannot stack a Modal or
    /// rearm focus (R5).
    fn confirm_or_reopen(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.exit_confirm_dialog.open();
    }

    /// Automatic options (R10 step 1 / R11): one CancelClose, then the
    /// deferred-close flag; the batch itself is queued right after.
    fn cancel_and_prepare_automatic_close(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.close_after_drain = true;
    }

    /// Copies the REQUEST-TIME `running_timers()` ids in ascending persisted
    /// creation (slice) order and appends exactly one EXISTING Apply per id
    /// (R10 steps 2–3 / R11). No new TabAction, no bulk path, no per-timer
    /// debounce marking. An empty batch is never queued (zero RUNNING timers
    /// yields `CloseDirectly` and never reaches this method).
    fn queue_running_batch(&mut self, actions: &mut Vec<TabAction>, action: TimerAction) {
        let running_ids: Vec<i64> = self
            .app_state
            .running_timers()
            .iter()
            .map(StoredTimer::id)
            .collect();
        for timer_id in running_ids {
            actions.push(TabAction::Apply { timer_id, action });
        }
    }

    /// R13 step 5: the exit modal renders LAST, after the crash modal, so it
    /// is topmost for the close decision (R16).
    pub(super) fn show_exit_confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.exit_confirm_dialog.is_open() {
            return;
        }
        let mut view = ExitConfirmDialogView {
            state: &mut self.exit_confirm_dialog,
            debounce: &mut self.debounce,
        };
        if view.show(ctx) {
            self.close_after_drain = true;
        }
    }

    /// R13 step 10 / R5: authorize the programmatic close FIRST so the same
    /// interception logic cannot cancel it, clear the deferred flag, then
    /// send exactly ONE `ViewportCommand::Close`. The actual shutdown later
    /// runs the unchanged `on_exit` (checkpoint clear → geometry, R14).
    pub(super) fn close_after_drain_if_authorized(&mut self, ctx: &egui::Context) {
        if !self.close_after_drain {
            return;
        }
        self.allowed_to_close = true;
        self.close_after_drain = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}
```

Notes for the implementer:
- `TimerAction` is `Copy` — passing it into `queue_running_batch` is fine (2 params: `actions`, `action`; the method is on `self`).
- Max-depth/single-section conditions: every `if` above is single-section. The two-nested-`if` shape in `apply_close_directive`'s match arms is fine (match arms, not boolean conditions).
- The empty-batch case for options 3/4 cannot occur (the directive returns `CloseDirectly` at zero RUNNING timers); do not add defensive empty checks.
- No repaint request anywhere in this child (R15).

### Step 10 — Wire the shell: `src/app/tempus_deck_app.rs` (159 → ~180)

- Add child declaration: `mod exit;` (alphabetically before `mod recovery;`).
- Add imports:

```rust
use super::exit_behavior::ExitBehavior;
use super::exit_confirm_dialog_state::ExitConfirmDialogState;
```

- Add four private fields to the struct (after `crash_recovery_dialog: CrashRecoveryDialogState,`):

```rust
    exit_behavior: ExitBehavior,
    exit_confirm_dialog: ExitConfirmDialogState,
    allowed_to_close: bool,
    close_after_drain: bool,
```

- In `with_state`, read the cached value BEFORE the move, alongside the existing crash-staleness read (R3):

```rust
        let stale_checkpoint_exists = app_state.stale_crash_checkpoint_exists();
        let exit_behavior = app_state.exit_behavior();
```

and initialize:

```rust
            exit_behavior: ExitBehavior::default(),
            exit_confirm_dialog: ExitConfirmDialogState::default(),
            allowed_to_close: false,
            close_after_drain: false,
```

(then overwrite `exit_behavior` in the struct literal with the local — simplest exact form: initialize `exit_behavior` directly from the local variable, i.e. `exit_behavior,` using field-init shorthand; the `ExitBehavior::default()` line above is shown only for the other three fields. Final literal: `exit_behavior, exit_confirm_dialog: ExitConfirmDialogState::default(), allowed_to_close: false, close_after_drain: false,`.)

- In `update()`, insert exactly three calls at the R13 positions:

```rust
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_initial_window_size_once(ctx);
        self.capture_geometry_snapshot(ctx);
        let mut actions = Vec::new();
        self.handle_close_request(ctx, &mut actions);
        let now = now_unix();
        // ... existing CentralPanel block, info windows, History modal,
        // crash modal: UNCHANGED ...
        self.show_crash_recovery_dialog(ctx, &mut actions);
        self.show_exit_confirm_dialog(ctx);
        let repaint_required = self.drain_actions(actions);
        self.save_checkpoint_after_drain(now);
        if repaint_required {
            ctx.request_repaint();
        }
        if self.app_state.has_running_timers() {
            ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
        }
        self.close_after_drain_if_authorized(ctx);
    }
```

Exact insertion points: (1) `handle_close_request` immediately after `let mut actions = Vec::new();` and BEFORE `let now = now_unix();` (R13 step 2 before step 3); (2) `show_exit_confirm_dialog` immediately after `show_crash_recovery_dialog` and BEFORE `drain_actions` (steps 5→6); (3) `close_after_drain_if_authorized` as the LAST statement of `update`, after the 250 ms cadence block (step 10 after steps 8–9).

- `on_exit` body: UNCHANGED (R14/V16).
- Update the module doc comment to mention the exit-behavior close interception/delegated to the `exit` child.
- `tempus_deck_app.rs` declares NO new test module (spec §3.1).

### Step 11 — Drain integration tests: `src/app/action_drain_exit_tests.rs` (new, ~145 lines)

Declare from `src/app/action_drain.rs` (production dispatcher unchanged — spec §3.1):

```rust
#[cfg(test)]
#[path = "action_drain_exit_tests.rs"]
mod exit_tests;
```

(`action_drain.rs` 185 → ~189.)

Header of the test file:

```rust
//! Egui-free exit drain integration tests (compiled via `#[path]` from
//! `action_drain.rs`, spec R20 items 9–10): real in-memory SQLite, no egui
//! context, reusing the existing Pause-all local fixtures.

use super::pause_all_test_helpers::*;
use super::*;
use crate::domain::{EventKind, TimerState, UnixSeconds};
```

Two tests with EXACTLY these names:

9. **`stop_all_batch_stops_only_running_and_persists_each_stop`** — build `local_state()`; create three RUNNING timers (`create_running` at timestamps 1_700_000_000 / 1_700_000_100 / 1_700_000_200); pause the middle one (`pause_in_place`); snapshot `event_kinds` of the paused timer and of one pre-stopped timer (create a fourth, `stop_in_place` it, snapshot). Collect `running_ids(&state)` (which now excludes the paused and stopped timers) and map each id to `TabAction::Apply { timer_id, action: TimerAction::Stop }`. Build the full four-field `ActionDrain` exactly like `action_drain_pause_all_tests.rs` does (draft/windows/dialog locals) and drain. Assert:
   - `repaint_required` is true;
   - `running_ids(&state)` is empty and `!state.has_running_timers()`;
   - every formerly RUNNING timer has EXACTLY one `EventKind::Stopped` event and its last event is `Stopped` (`event_kinds(...).iter().filter(|k| **k == EventKind::Stopped).count() == 1`);
   - `event_kinds(&state, paused_id)` and `event_kinds(&state, stopped_id)` equal their snapshots (pre-Paused/pre-Stopped lists unchanged);
   - the formerly RUNNING ids moved to History: `state.stopped_timers().iter().map(StoredTimer::id).collect()` contains all three former running ids (newest stop first among them per the existing reload ordering — assert the set, not extra order, to stay ≤50 lines).
   - `TimerState::Stopped` asserted for one representative via `state.stored_timer_by_id(...)`.

10. **`stale_stop_batch_rolls_back_and_continues`** — build `local_state()` with two RUNNING timers; queue in order: `Stop(first)`, `Stop(first)` (duplicate — stale on its turn), `Stop(second)`; drain with the same four-field construction. Assert:
   - `repaint_required` is true (accepted work OR-accumulates);
   - `first` is `TimerState::Stopped` with EXACTLY one Stopped event (no duplicate);
   - `second` is `TimerState::Stopped` with exactly one Stopped event (later actions executed after the stale one);
   - no extra Paused events anywhere (`paused_event_count` == 0 for both).

Keep each test ≤50 lines (reuse `event_kinds`/`paused_event_count`/`running_ids`/`active_ids` from `pause_all_test_helpers`; add NO new helper — if you need a stopped-event counter, inline the `.filter(...).count()` expression in the test bodies).

`action_drain_history_tests.rs`, `action_drain_pause_all_tests.rs`, `action_drain_repaint_tests.rs` and their helpers otherwise stay UNCHANGED.

### Step 12 — Container gate (after ALL `src/` steps above are complete)

1. Call `alpine-vm_vm_status` FIRST (mandatory before any VM command).
2. Run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

(via `alpine-vm_vm_run_command`, `docker` allowlisted prefix). The exit code is authoritative (cargo stderr may be missing from MCP capture); logs under `logs/checks/` (gitignored).

3. Required result: exit code 0 and `ALL CHECKS PASSED` (fmt-check, locked check, all existing + new tests, clippy). Host Cargo is PROHIBITED.
4. **Single fmt fallback rule:** if (and only if) the ONLY failure is fmt-check, run exactly once:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt
```

then re-run the dev-checks command once more. Any other failure (check/test/clippy) must be fixed in the source and the full gate re-run.
5. Dead-code risk note (Task 2 precedent): clippy runs on the lib target without `--all-targets`; every new `pub(crate)` API here is wired within this same change set, so no dead-code warning is expected. If one appears, it means a step above was skipped — complete the wiring; do NOT add `#[allow]`.

### Step 13 — Git commits (local only; after the gate is green)

Before every commit: read `.gitignore`, run `git status`, stage ONLY the listed files, verify nothing gitignored (`logs/`, `dist/`, `target/`, etc.) is staged.

**Commit A — store + persistence + boot wiring** (Steps 1–4):

```text
git add src/app/exit_behavior.rs src/app/exit_behavior_tests.rs src/app/app_state_sources.rs src/app/app_state/exit_behavior.rs src/app/app_state.rs src/app/mod.rs src/main.rs src/app/app_state_test_helpers.rs src/app/action_drain_pause_all_test_helpers.rs src/app/action_drain_history_tests.rs src/app/action_drain_repaint_test_helpers.rs
git commit -m "feat(app): persist exit-behavior setting with boot default materialization"
```

**Commit B — close interception + modal + gates + drain tests** (Steps 5–6, 8–11; `mod.rs` completes here):

```text
git add src/app/exit_confirm_dialog_state.rs src/app/exit_confirm_dialog_state_tests.rs src/app/exit_confirm_dialog.rs src/app/debounce.rs src/app/debounce_exit_tests.rs src/app/style.rs src/app/tempus_deck_app/exit.rs src/app/tempus_deck_app.rs src/app/action_drain.rs src/app/action_drain_exit_tests.rs src/app/mod.rs
git commit -m "feat(app): intercept native close per exit behavior with confirm modal and gates"
```

(Commit-split precedent: Wave 4 Task 2 split Commit A store / Commit B UI with one gate after all wiring; both commits together form the gate-verified tree. Commit A is self-contained and compiles alone — its new `ExitBehaviorStore::new` is production-called from `main.rs`, `behavior()` from the AppState child.)

**Commit C — docs (Step 14):**

```text
git add .agent/project-info/architecture.md docs/egui-ui-conventions.md .agent/project-structure.md
git commit -m "docs: exit-behavior close flow, conventions and structure"
```

No push, no TODO edits, no version change.

### Step 14 — Documentation updates (content sketches, exact sections)

**14a. `.agent/project-info/architecture.md`:**

- Module Map, `app/` bullet: after the Wave 4 Task 2 paragraph, replace the trailing "Planned: dialogs — exit confirm (Wave 4), ..." line's exit-confirm mention with an implemented Wave 4 Task 3 paragraph naming: `exit_behavior.rs` (egui-free `ExitBehavior`/`ExitDirective`/`ExitBehaviorStore`, strict canonical codec `close`/`notify`/`pause_all`/`stop_all`, default `Notify`, one boot `get`, missing/malformed → one canonical `notify` upsert, cached reads, second independent settings connection in the boot chain), the private `app_state/exit_behavior.rs` accessor, `exit_confirm_dialog_state.rs` + `exit_confirm_dialog.rs` (id `exit_confirm_close`, exact texts, Close→Cancel row, one-shot Cancel focus, `EXIT_CONFIRM_DIALOG_SPACING`), the two independent 300 ms `allow_exit_close`/`allow_exit_cancel` gates, and the private `tempus_deck_app/exit.rs` child (CancelClose-only-when-intercepted, post-drain authorized `Close`, per-id Apply(Pause)/Apply(Stop) batches in ascending persisted-creation slice order).
- Data Flow: add a numbered item (after the checkpoint item) describing the exit flow: boot `exit.behavior` get/default materialization → `with_state` copies the cached `ExitBehavior` → each native close request evaluates the pure `(behavior, has_running_timers)` matrix → per option: direct close / CancelClose + confirm modal (confirmation or Escape/backdrop) / CancelClose + N×`Apply(Pause)` / CancelClose + N×`Apply(Stop)` queued before the single drain → deferred `ViewportCommand::Close` after both repaint sites → unchanged `on_exit` (checkpoint clear first, then geometry). State explicitly: zero-RUNNING always closes directly; Paused/Stopped timers receive no action from options 3/4; stale/failed close-time Applies roll back per-timer and the batch continues; no runtime DB reread of the setting (cache wins until a successful `save`/restart).
- Working Notes: add one bullet — "Exit behavior rule (Wave 4 Task 3): close interception lives in the private `tempus_deck_app/exit.rs` child; `allowed_to_close` guards the programmatic Close; the setting is read once at boot and persisted only at boot default materialization or an explicit `save` (Wave 5 UI); the sole checkpoint clear remains `on_exit` (every accepted clean close reaches it, a cancelled Notify request does not)."
- Critical Paths: amend the "Crash/close recovery" bullet: Task 3 close behavior now implemented.

**14b. `docs/egui-ui-conventions.md`:**

- §2 Contents: add `15. Exit behavior & close interception (`egui::Modal` + viewport commands)` link.
- §5 Debounce: add a bullet after the crash-recovery gates — the exit modal's `Close` and `Cancel` use TWO INDEPENDENT global optional-instant gates `allow_exit_close`/`mark_exit_close_used` and `allow_exit_cancel`/`mark_exit_cancel_used` (same 300 ms `DEBOUNCE_WINDOW`); marking one never closes the other or any pre-existing gate; Escape/backdrop dismissal is NOT debounced; automatic pause/stop-on-close marks neither gate. Extend the "mandatory pattern" method-name list with the four new names.
- §7 Immediate-mode data flow: extend the fixed shell-order list with the three new positions (close interception after the geometry capture and before the display `now`; exit modal after the crash modal; deferred `close_after_drain_if_authorized` after the 250 ms cadence), and add a paragraph: NO new `TabAction` — the interception child queues one existing `Apply(Pause)`/`Apply(Stop)` per request-time RUNNING id; the drain's existing rollback-and-continue and §6 classification apply; the programmatic Close is sent only after the complete drain.
- §8 Test placement: list the new `#[path]` modules (`exit_behavior_tests`, `exit_confirm_dialog_state_tests`, `debounce_exit_tests`, `action_drain_exit_tests`) and note the renderer files `exit_confirm_dialog.rs`/`tempus_deck_app/exit.rs` are untested by design.
- NEW §15 "Exit behavior & close interception (`egui::Modal` + viewport commands)": document (a) the store contract (key `exit.behavior`, strict codec, default `notify`, one boot get + at most one boot default/repair set, cache isolation); (b) the exact 4×2 matrix table; (c) the Modal composition — `egui::Modal::new(egui::Id::new("exit_confirm_close"))`, Body `Timers are still running.`, Body `Close TempusDeck?`, `add_space(EXIT_CONFIRM_DIALOG_SPACING)`, one `horizontal_wrapped` row `Close` then `Cancel`; never `egui::Window`/`.open(...)`/custom Area/ViewportBuilder; (d) focus/dismissal precedence (Close → Cancel → `should_close()`; one-shot Cancel focus per opening; keyboard-accessible full-word buttons); (e) the native-close protocol (`ctx.input(|input| input.viewport().close_requested())`, `CancelClose` only when intercepted, `allowed_to_close` guard, one deferred `ViewportCommand::Close` after the drain, no manual `on_exit`); (f) the two independent 300 ms gates; (g) the shell order positions; (h) the `on_exit` boundary (sole clear site; cancelled close reaches neither write). Do NOT weaken §6's two-site repaint rule or §14's crash semantics — reference them.

**14c. `.agent/project-structure.md`:**

- Update the `main.rs` bullet's boot chain text (second settings connection → `ExitBehaviorStore` boot read/default materialization between the geometry store and the checkpoint store).
- Update the `app/` intro line and `mod.rs` bullet: the three new private modules (`exit_behavior`, `exit_confirm_dialog`, `exit_confirm_dialog_state`) and the new boot-required re-export `ExitBehaviorStore` (only new re-export; the enum/directive/dialog/shell-child/debounce internals stay module-private).
- Update the `tempus_deck_app.rs`/`tempus_deck_app/` bullets: the four shell fields (`exit_behavior`, `exit_confirm_dialog`, `allowed_to_close`, `close_after_drain`), `with_state` copying the cached behavior before the move, the R13 order insertions, and the private `mod exit;`.
- Add new bullets for `exit_behavior.rs` (+ its tests), `app_state/exit_behavior.rs`, `exit_confirm_dialog_state.rs` (+ tests), `exit_confirm_dialog.rs`, `tempus_deck_app/exit.rs`, `debounce_exit_tests.rs`, `action_drain_exit_tests.rs`; amend `app_state_sources.rs`, `app_state_test_helpers.rs`, `debounce.rs`, `action_drain.rs`, `style.rs` bullets (two gates, one token, one field, one test decl).
- Update the trailing "planned" note: remove "exit-confirm dialog (Wave 4 Task 3)" from the planned list (it is now implemented); keep `settings/` (Wave 5) and layout switching.

---

## 6. Test/build verification summary (what the gate must prove)

New test modules (all egui-free, real in-memory SQLite where a store is involved):

| Module (declared from) | Test names | Proves |
|---|---|---|
| `exit_behavior_tests.rs` (from `exit_behavior.rs`) | `default_and_codec_are_exact`, `parse_rejects_noncanonical_values`, `close_directive_covers_running_and_no_running_matrix`, `missing_row_persists_notify_and_survives_reconstruction`, `malformed_row_falls_back_and_rewrites_notify`, `every_option_save_reconstruct_round_trip`, `behavior_is_cached_after_boot_read` | R1/R2/R4/R19 (V1–V3, V5, V23) |
| `exit_confirm_dialog_state_tests.rs` (from `exit_confirm_dialog_state.rs`) | `default_state_is_closed_without_grants_or_focus`, `first_open_arms_one_cancel_focus_and_repeated_open_is_idempotent`, `confirm_close_grants_exactly_once_and_closes`, `dismiss_closes_without_close_grant_and_clears_focus`, `reopen_after_dismissal_arms_a_fresh_cancel_focus` | §3.4/R7/R8/R20 (V9/V10) |
| `debounce_exit_tests.rs` (from `debounce.rs`) | `exit_close_gate_has_the_same_300ms_window`, `exit_cancel_gate_has_the_same_300ms_window`, `exit_gates_are_independent_of_each_other_and_every_existing_gate` | R9/R20 (V11) |
| `action_drain_exit_tests.rs` (from `action_drain.rs`) | `stop_all_batch_stops_only_running_and_persists_each_stop`, `stale_stop_batch_rolls_back_and_continues` | R11/R12/R20 (V13/V14) |

Plus: all existing suites keep passing (`app_state_*`, `action_drain_*`, `debounce_tests`, `debounce_crash_recovery_tests`, `checkpoint_store_tests`, `window_geometry_tests`, `window_sizing_tests`, persistence tests, domain/time tests). Renderer files (`exit_confirm_dialog.rs`, `tempus_deck_app/exit.rs`, `tempus_deck_app.rs`) stay untested by design; native close delivery, dialog visuals and focus are OPERATOR evidence only (OP-T3-1..10 remain PENDING; container success is never Windows GUI evidence — V28).

Static self-check before the gate (V6/V15/V16/V18/V21/V22): re-read the diff and confirm — exactly two repaint call sites remain in `update`; `CancelClose` appears only in the interception child; `ViewportCommand::Close` appears only in `close_after_drain_if_authorized`; no `close_requested` read outside `handle_close_request`; no setting get/set outside the store + fixtures; `on_exit` untouched; no new `TabAction`/`DebounceAction`; every touched file ≤200 lines and every new method ≤50 lines.

---

## 7. Task 2 coordination (checkpoint clear-preservation boundary)

- The ONLY production checkpoint clear remains `tempus_deck_app/recovery.rs::clear_checkpoint_on_exit`, called by `on_exit`. Task 3 adds NO clear/save anywhere (interceptor, dialog, store, `Drop`).
- Every accepted clean close (direct, zero-RUNNING, Notify-confirmed, Pause-all, Stop-all) reaches the unchanged `on_exit` sequence; a cancelled Notify request does not (app stays open).
- R10/R11 transition commits happen through the drain BEFORE the deferred Close command, hence before the checkpoint clear and the geometry write. Successful batches leave zero RUNNING timers so post-drain checkpoint scheduling writes nothing new; `on_exit` still clears unconditionally.
- While only the exit modal is open, `save_checkpoint_after_drain` continues normally (its skip rule keys on the CRASH prompt only). Do not touch `recovery.rs`.
- Architecture/conventions docs must state this boundary verbatim-in-meaning (R14/V16/V17).

---

## 8. Explicitly NOT done by this plan (and by Task 3)

- No Settings-tab controls, settings editor, or portable settings file (Wave 5).
- No runtime change of the behavior while the process is open (no per-frame read; OP-T3-7 proves cache isolation).
- No system-tray close, shutdown/logoff interception, forced-kill handling, multi-instance coordination, or native OS dialog.
- No Tasks 1/2/4 implementation work; no TODO-file status edits; no push; no version change.
- Windows GUI/process validation (OP-T3-1..10) is operator work after 4.2–4.5a.

---

## 9. Execution checklist (ordered, checkable)

1. [ ] Step 1: create `src/app/exit_behavior.rs` (enum + directive + store + test decl)
2. [ ] Step 2: create `src/app/exit_behavior_tests.rs` (7 named tests)
3. [ ] Step 3: boot wiring (`app_state_sources.rs`, `app_state/exit_behavior.rs`, `app_state.rs`, `main.rs`, `app/mod.rs` partial)
4. [ ] Step 4: five fixture sites gain `exit_behavior_store`
5. [ ] Step 5: `exit_confirm_dialog_state.rs` + 5 named tests
6. [ ] Step 6: two debounce gates + `debounce_exit_tests.rs` (3 named tests)
7. [ ] Step 7: `EXIT_CONFIRM_DIALOG_SPACING` in `style.rs`
8. [ ] Step 8: `exit_confirm_dialog.rs` + remaining `mod.rs` declarations
9. [ ] Step 9: `tempus_deck_app/exit.rs` child
10. [ ] Step 10: shell wiring in `tempus_deck_app.rs` (3 update() insertions + fields + constructor)
11. [ ] Step 11: `action_drain_exit_tests.rs` (2 named tests) + declaration from `action_drain.rs`
12. [ ] Step 12: `vm_status` → container gate (exit 0 + `ALL CHECKS PASSED`; single cargo-fmt fallback rule)
13. [ ] Step 13: commits A, B, C with the exact messages; gitignore compliance before each
14. [ ] Step 14: docs (architecture.md, conventions incl. new §15, project-structure.md) — Commit C
15. [ ] Static self-check of §6 before the gate; report V1–V28-relevant evidence pointers in the task summary

Return to the caller after Step 14; 4.3 code review, 4.5a verification (V1–V28 + OP-T3-1..10) and 4.6 are subsequent workflow steps, NOT part of this plan.
