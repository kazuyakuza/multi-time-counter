# Wave 5 Task 1 — Step 4.3 Simplification Plan (behavior-preserving)

- **Date:** 2026-12-17 · **Branch:** `feat/wave5-settings-hourly-rate` · **Reviewed range:** `main..cf95dd3`
- **Normative inputs:** TODO Task 1, spec R1–R24, plan D1–D4 (§2). This plan changes NO spec-pinned behavior; every item is provably equivalent to the current code except **F1**, which is BLOCKED pending the caller's decision (see §4).
- **Executor:** implementer (junior, 50% restriction). Apply items S1→S5 in order, verbatim. No judgment calls, no extra changes, no gate run by the implementer — the caller runs the container gate after all edits.
- **Gate expectation after S1–S5:** all 354 existing tests still pass, zero clippy warnings.

## 1. S1 — `src/app/settings_tab.rs`: one `SettingsChoiceControls` factory

The identical 4-field parameter-object construction is repeated three times (lines 39–44, 52–55, 63–66). Replace the three section methods and add one factory.

Add inside `impl SettingsTabView<'_>` (before `render_time_display_section`):

```rust
    fn choice_controls(&mut self) -> SettingsChoiceControls<'_> {
        SettingsChoiceControls {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        }
    }
```

Replace the three bodies with:

```rust
    fn render_time_display_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Time display");
        self.choice_controls().render_time_display(ui);
    }

    fn render_layout_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Layout");
        self.choice_controls().render_layout(ui);
    }

    fn render_exit_behavior_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Exit behavior");
        self.choice_controls().render_exit_behavior(ui);
    }
```

Do NOT touch `render_hourly_rate_section`, `render_error_row_if_present`, `render_about_section`, or `show`. Rendered widget order, spacing, and queued actions are identical (same field values, same call order, `show` unchanged).

## 2. S2 — redundant Save predicate + dead `defaults_are_valid`

`SettingsSession::defaults_are_valid()` is defined as `self.defaults_candidate().is_some()`, and `save_defaults_enabled` then calls `defaults_candidate()` again — the first check is strictly subsumed by `is_some_and`. Removing the redundant conjunction also removes the only production caller of `defaults_are_valid`, so the method must go too (otherwise lib-target `dead_code` fails clippy `-D warnings`).

**2a.** `src/app/settings_hourly_rate.rs` — replace the body of `save_defaults_enabled` (lines 79–86) with:

```rust
    fn save_defaults_enabled(&self, cached: &HourlyRateDefaults) -> bool {
        self.debounce.allow_hourly_rate_defaults()
            && self
                .session
                .defaults_candidate()
                .is_some_and(|candidate| candidate != *cached)
    }
```

**2b.** `src/app/settings_session.rs` — delete the whole method (lines 42–44):

```rust
    pub(crate) fn defaults_are_valid(&self) -> bool {
        self.defaults_candidate().is_some()
    }
```

Keep its doc-comment line `/// `Ok` only when both raw drafts validate...` attached to `defaults_candidate` as it already is (no comment change needed; the doc above `defaults_candidate` stays).

**2c.** `src/app/settings_session_tests.rs` — two assertion replacements:
- Line 18 `assert!(session.defaults_are_valid());` → `assert!(session.defaults_candidate().is_some());`
- Line 25 `assert!(!session.defaults_are_valid());` → `assert!(session.defaults_candidate().is_none());`

Save-enable semantics (R5: gate ∧ valid ∧ differs) and every rendered state are identical.

## 3. S3 — consolidate duplicated test helpers

`unique_settings_directory` exists three times with identical bodies (only the literal prefix differs): `src/settings/app_settings_store_tests.rs:29` (`"store-"`), `src/settings/portable_settings_tests.rs:14` (`"test-"`), `src/app/app_state_test_helpers.rs:15` (`"fixture-"`). `field_value` exists twice identically: `app_settings_store_tests.rs:46`, `portable_settings_tests.rs:33`. Also `app_state_test_helpers.rs:28` hard-codes the literal `"tempusdeck-settings.txt"` instead of the existing constant.

**3a. NEW file `src/settings/test_helpers.rs`:**

```rust
//! Test-only helpers shared by every settings persistence test: unique
//! gitignored `target/settings-tests/` directories and portable field lookup.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) fn unique_settings_directory(kind: &str) -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory =
        PathBuf::from("target/settings-tests").join(format!("{kind}-{}-{}", std::process::id(), id));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

pub(crate) fn field_value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .rev()
        .find(|(field_key, _)| field_key == key)
        .map(|(_, value)| value.as_str())
}
```

**3b.** `src/settings/mod.rs` — after `mod settings_codec;` add:

```rust
#[cfg(test)]
pub(crate) mod test_helpers;
```

**3c.** `src/settings/app_settings_store_tests.rs`:
- Delete local `unique_settings_directory` (lines 29–36) and `field_value` (lines 46–52); delete `use std::sync::atomic::{AtomicUsize, Ordering};`.
- Add `use crate::settings::test_helpers::{field_value, unique_settings_directory};`.
- Change every `unique_settings_directory()` call to `unique_settings_directory("store")` (6 call sites).
- Keep `in_memory_settings`, `portable_path`, `ALL_KEYS` as they are (still `pub(super)`, still used by `failure_tests`).

**3d.** `src/settings/app_settings_store_failure_tests.rs` — replace lines 8–10 (`use super::tests::{field_value, in_memory_settings, portable_path, unique_settings_directory, ALL_KEYS};`) with:

```rust
use crate::settings::test_helpers::{field_value, unique_settings_directory};
use super::tests::{in_memory_settings, portable_path, ALL_KEYS};
```

and change the five `unique_settings_directory()` calls to `unique_settings_directory("store")`.

**3e.** `src/settings/portable_settings_tests.rs`:
- Delete local `unique_settings_directory` (lines 14–21) and `field_value` (lines 33–39); delete `use std::sync::atomic::{AtomicUsize, Ordering};`.
- Add `use crate::settings::test_helpers::{field_value, unique_settings_directory};`.
- Change both `unique_settings_directory()` calls to `unique_settings_directory("test")`.

**3f.** `src/app/app_state_test_helpers.rs`:
- Delete local `unique_settings_directory` (lines 15–25) and `use std::sync::atomic::{AtomicUsize, Ordering};`.
- Change `use crate::settings::AppSettingsStore;` to `use crate::settings::{AppSettingsStore, PORTABLE_SETTINGS_FILE_NAME};`.
- Replace the body of `fixture_portable_path` with:

```rust
    crate::settings::test_helpers::unique_settings_directory("fixture")
        .join(PORTABLE_SETTINGS_FILE_NAME)
```

Same directory scheme (`target/settings-tests/<kind>-<pid>-<n>`), same uniqueness guarantees; test behavior unchanged.

## 4. S4 — visibility tightenings (prefer-private rule; no runtime effect)

- `src/settings/portable_settings.rs` line 11 is used only inside the crate (`main.rs` never references it — verified by grep; consumers are `resolve_settings_file`, tests, and S3f). Change `src/settings/mod.rs` line 14 from
  `pub use portable_settings::{resolve_settings_file, APPDATA_ENV_NAME, PORTABLE_SETTINGS_FILE_NAME};`
  to
  ```rust
  pub use portable_settings::{resolve_settings_file, APPDATA_ENV_NAME};
  ```
  and add `pub(crate) use portable_settings::PORTABLE_SETTINGS_FILE_NAME;` to the `pub(crate)` group. Keep `resolve_settings_file`/`APPDATA_ENV_NAME` `pub` (used by `main.rs`).
- `src/settings/layout_orientation.rs`: `pub fn parse` → `pub(crate) fn parse`; `pub fn as_str` → `pub(crate) fn as_str`. The TYPE must stay `pub` (it flows through the public `LaunchInput.orientation` via the `window_sizing` alias); the methods are crate-internal only (verified by grep).
- `src/settings/hourly_rate_defaults.rs`: `pub(crate) const DEFAULT_MONEY_SYMBOL` → `const DEFAULT_MONEY_SYMBOL` (used only in its own file and its `#[path]` child test, which sees private items).

## 5. S5 — `src/settings/settings_codec.rs`: `encode_rate_mode` body

Replace lines 41–47 with:

```rust
pub(crate) fn encode_rate_mode(enabled: bool) -> String {
    enabled.to_string()
}
```

`bool`'s `Display` is exactly `"true"`/`"false"`; the codec tests remain green unchanged.

## 6. F1 — BLOCKED, caller decision required (NOT behavior-preserving for current code)

Spec-pinned D3 rule 2: a portable field that is **present but fails strict decode** must fall through to the **DB row**, then to the default. The implementation merges file fields over DB values by key regardless of decodability (`merge_values`, `app_settings_store.rs:139–148`), so in that edge case an invalid file value shadows a valid DB row and the **default** wins. No existing test pins either behavior (only wholesale-rejection fallback is tested). Details and the full restore-the-plan-structure fix are in the returned task message; DO NOT implement F1 unless the caller marks it APPROVED in that message.

## 7. Post-apply checklist (implementer, before handing back)

- Re-run `cargo fmt` expectations: keep rustfmt-default formatting (the gate's `fmt-check` will catch deviations).
- Line caps: `settings_tab.rs` ~86, `app_settings_store_tests.rs` ~163, `portable_settings_tests.rs` ~128 — all ≤200 ✓.
- No file outside the listed ones is touched; no `src/main.rs`, `src/app/app_state.rs`, renderer-behavior, store, codec-semantics or drain change.
