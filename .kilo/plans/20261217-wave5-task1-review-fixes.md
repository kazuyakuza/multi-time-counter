# Wave 5 Task 1 — Code Review Fix Plan (cycle 1)

- **Workflow step:** Task 1, 4.3 review follow-up (fixes only)
- **Date:** 2026-12-17
- **Branch:** `feat/wave5-settings-hourly-rate` (version `0.4.0`)
- **Reviewed commits:** `23d1b15`, `2c7378d`, `c6a0ce9`, `cf95dd3`
- **Executor:** implementer (junior, under 50% restriction — apply only the pinned edits below; do not widen scope)
- **Scope:** `src/` edits for the six findings below only. No docs, TODO, plan/spec, dependency, or other task edits. No push.

## Findings

| # | Severity | Finding | Requirement |
|---|---|---|---|
| 1 | CRITICAL | `AppSettingsStore::boot` merges file values over DB values **before** decoding (`merge_values`), so an invalid portable-file value for key K overwrites the valid SQLite row for K in the map and resolution falls to the default instead of the DB row. | D3 rule 2 (file value that fails strict decode → DB row decoded and used); R19.4 |
| 2 | CRITICAL | `if response.clicked() && enabled` is a compound boolean condition in an `if` statement. | Single-section boolean conditions rule; plan §4.10 required a local bool first |
| 3 | CRITICAL | Required test `segment_toggle_enabled_matrix_never_allows_both_hidden` (exact three-state HH/SS enabled table + restoration path for the hidden segment) is missing; `settings_choice_controls.rs` has no test module. | Spec R18.5 |
| 4 | CRITICAL | `existing_marks()` in `debounce/settings_tests.rs` omits `mark_crash_pause_all_used` and `mark_exit_cancel_used`, so reverse-direction independence is not asserted for those existing gates, including exit-modal Cancel. | Spec R20.3 (`explicitly including exit-modal Close/Cancel and Running Pause-all`, both directions) |
| 5 | MINOR | `tabs.rs` module doc still says `Settings is a Wave 5 placeholder.` | Stale documentation of implemented behavior |
| 6 | MINOR | `settings_failure_records_error_and_requires_followup` asserts only `error().is_some()` instead of the full typed `SettingsError` text. | Spec R21.3 / plan §6.2.10 |

## Fix steps

### Step 1 — `src/settings/settings_codec.rs`: strict per-key validation filter (Finding 1)

1. Add at the top with the std imports: `use std::collections::HashMap;`
2. Change the settings import to: `use crate::settings::{AppSettings, ExitBehavior, HourlyRateDefaults, LayoutOrientation};`
3. Insert the following two functions immediately before the `#[cfg(test)]` block (file grows 110 → ~140 lines, still ≤200):

```rust
/// Keeps the last occurrence of each parsed portable key whose value strictly
/// decodes for that key (D1 last-duplicate-wins + D3 per-field DB fallback).
pub(crate) fn validated_file_fields(fields: &[(String, String)]) -> Vec<(String, String)> {
    let mut last_by_key: HashMap<&str, &str> = HashMap::new();
    for (key, value) in fields {
        last_by_key.insert(key.as_str(), value.as_str());
    }
    last_by_key
        .into_iter()
        .filter(|(key, value)| value_decodes(key, value))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn value_decodes(key: &str, value: &str) -> bool {
    match key {
        TIME_SEGMENT_VISIBILITY_KEY => decode_segment_visibility(value).is_some(),
        LAYOUT_ORIENTATION_KEY => LayoutOrientation::parse(value).is_some(),
        EXIT_BEHAVIOR_KEY => ExitBehavior::parse(value).is_some(),
        HOURLY_RATE_MODE_KEY => decode_rate_mode(value).is_some(),
        HOURLY_RATE_DEFAULT_SYMBOL_KEY => decode_symbol(value).is_some(),
        HOURLY_RATE_DEFAULT_RATE_KEY => decode_rate_amount(value).is_some(),
        _ => false,
    }
}
```

Notes: duplicate keys resolve to the LAST occurrence first; an invalid last occurrence is dropped (DB fallback), never replaced by an earlier duplicate. Unknown keys are dropped (never override anything).

### Step 2 — `src/settings/app_settings_store.rs`: only valid file fields override DB (Finding 1)

Replace the whole `merge_values` function (currently lines 139–148) with exactly (same line count; file stays 198 lines ≤200):

```rust
fn merge_values(
    file_fields: &[(String, String)],
    db_values: DatabaseSettingsValues,
) -> HashMap<String, String> {
    let mut values: HashMap<String, String> = db_values.into_pairs().into_iter().collect();
    for (key, value) in settings_codec::validated_file_fields(file_fields) {
        values.insert(key, value);
    }
    values
}
```

Behavior after this edit: valid file value → wins per field; invalid/missing file value → DB row stays in the map and is decoded (invalid DB row still falls to default in `resolve_parts`); no source → default. Do not change `resolve_parts`, `resolve_defaults`, `write_db_values`, or the D4 dual-write order.

### Step 3 — `src/settings/app_settings_store_tests.rs`: D3 invalid-file fallback test (Finding 1)

Append before EOF (file grows 176 → ~192 lines ≤200):

```rust
#[test]
fn invalid_file_values_fall_back_to_db() {
    let directory = unique_settings_directory();
    let path = portable_path(&directory);
    let mut repository = in_memory_settings();
    repository.set(LAYOUT_ORIENTATION_KEY, "horizontal").unwrap();
    repository
        .set(HOURLY_RATE_DEFAULT_SYMBOL_KEY, "€")
        .unwrap();
    let text = "version=1\nlayout.orientation=sideways\nhourly_rate.default_symbol=a\u{7}b\n";
    std::fs::write(&path, text).unwrap();
    let store = AppSettingsStore::boot(repository, path).unwrap();
    assert_eq!(
        store.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    assert_eq!(store.settings().hourly_rate_defaults().symbol(), "€");
    std::fs::remove_dir_all(&directory).unwrap();
}
```

(`LayoutOrientation` and the two key constants are already imported in this test file.)

### Step 4 — `src/app/settings_hourly_rate.rs`: single-section condition (Finding 2)

In `render_defaults_editors`, replace:

```rust
        if response.clicked() && enabled {
            self.mark_defaults_change();
        }
```

with:

```rust
        let saves_defaults = response.clicked() && enabled;
        if saves_defaults {
            self.mark_defaults_change();
        }
```

File grows 103 → 104 lines. No other change in this file.

### Step 5 — `src/app/settings_choice_controls.rs` + new test file (Finding 3)

1. Append to `src/app/settings_choice_controls.rs` (before EOF; file 135 → ~140 lines):

```rust

#[cfg(test)]
#[path = "settings_choice_controls_tests.rs"]
mod tests;
```

2. Create `src/app/settings_choice_controls_tests.rs` with exactly this content (~38 lines, egui-free — no `egui::Context` or render call):

```rust
//! Egui-free HH/SS toggle-enabled matrix tests (R18.5). No egui context is
//! created; the named enabled helpers are exercised directly.

use crate::settings::HourlyRateDefaults;

use super::*;

#[test]
fn segment_toggle_enabled_matrix_never_allows_both_hidden() {
    let settings = AppSettings::default();
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    let mut debounce = DebounceClock::new();
    let mut actions = Vec::new();
    let controls = SettingsChoiceControls {
        settings: &settings,
        session: &mut session,
        debounce: &mut debounce,
        actions: &mut actions,
    };
    let both_visible = SegmentVisibility::all_visible();
    let hours_only = SegmentVisibility::new(true, false).unwrap();
    let seconds_only = SegmentVisibility::new(false, true).unwrap();
    assert!(controls.hours_toggle_enabled(both_visible));
    assert!(controls.seconds_toggle_enabled(both_visible));
    assert!(!controls.hours_toggle_enabled(hours_only));
    assert!(controls.seconds_toggle_enabled(hours_only));
    assert!(controls.hours_toggle_enabled(seconds_only));
    assert!(!controls.seconds_toggle_enabled(seconds_only));
    assert!(controls.seconds_toggle_enabled(hours_only));
    assert!(SegmentVisibility::new(hours_only.shows_hours(), true).is_ok());
    assert!(controls.hours_toggle_enabled(seconds_only));
    assert!(SegmentVisibility::new(true, seconds_only.shows_seconds()).is_ok());
}
```

(If rustfmt/borrow rules require, the only permitted adaptation is keeping the same three-state assertions and restoration assertions; do not add renderer/egui calls.)

### Step 6 — `src/app/debounce/settings_tests.rs`: full bidirectional independence (Finding 4)

In `existing_marks()` change the return type length from `10` to `12` and add the two missing global marks so the array ends with exit-modal Close then Cancel and includes crash Pause-all next to crash Restore:

```rust
fn existing_marks() -> [&'static dyn Fn(&mut DebounceClock); 12] {
    [
        &|clock| clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause)),
        &|clock| clock.mark_used(1, DebounceAction::OpenInfo),
        &|clock| clock.mark_used(1, DebounceAction::SaveDetails),
        &|clock| clock.mark_used(1, DebounceAction::RemoveHistoryTimer),
        &|clock| clock.mark_creation_used(),
        &|clock| clock.mark_history_restore_prompt_used(),
        &|clock| clock.mark_history_restore_used(),
        &|clock| clock.mark_pause_all_used(),
        &|clock| clock.mark_crash_restore_used(),
        &|clock| clock.mark_crash_pause_all_used(),
        &|clock| clock.mark_exit_close_used(),
        &|clock| clock.mark_exit_cancel_used(),
    ]
}
```

File grows 134 → ~136 lines. `assert_existing_gates_open` already checks both directions' target gate list; no other edit in this file.

### Step 7 — `src/app/tabs.rs`: stale doc line (Finding 5)

In the `//!` module doc (lines 1–6), replace the sentence `Settings is a Wave 5 placeholder.` with `Settings renders the Settings tab (`SettingsTabView`).` Keep the surrounding doc text and line count unchanged. No code change in `tabs.rs`.

### Step 8 — `src/app/action_drain/settings_tests.rs`: full error text assertion (Finding 6)

In `settings_failure_records_error_and_requires_followup`, replace:

```rust
    assert!(drain.settings_session.error().is_some());
```

with:

```rust
    let error = drain.settings_session.error().unwrap();
    assert!(error.starts_with("database settings write failure:"));
```

File grows 186 → 188 lines ≤200. No other change in this test.

### Step 9 — Verification and commit

1. Re-check touched file line counts: `settings_codec.rs`, `app_settings_store.rs` (must stay 198), `app_settings_store_tests.rs`, `settings_hourly_rate.rs`, `settings_choice_controls.rs`, `settings_choice_controls_tests.rs`, `debounce/settings_tests.rs`, `tabs.rs`, `action_drain/settings_tests.rs` — every `src/` file must be ≤200 lines; every function/test body ≤50 lines; depth ≤2; ≤2 args.
2. Container gate (Alpine VM; `vm_status` first; host Cargo prohibited), run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required: exit code 0 and `ALL CHECKS PASSED` (fmt-check, locked check, tests, clippy).
3. Read `.gitignore`, run `git status`, stage ONLY the files touched by Steps 1–8, and commit once (e.g. `fix(settings): honor per-field DB fallback and close review gaps`). No push. Do not touch `.agent/project-info/context.md`, the untracked plans/specs, docs, TODO, Cargo files, or Tasks 2–4.

## Reviewed deviations accepted without action (for the record)

- Test-file splits for the 200-line cap: `src/settings/app_settings_store_failure_tests.rs`, `src/app/action_drain/settings_rate_tests.rs`, `src/app/action_drain_repaint_extra_tests.rs` (relocated repaint tests are verbatim, no assertion weakened).
- Commit `c6a0ce9` syncing `Cargo.lock` package version `0.3.0 → 0.4.0`: required by the earlier `a6971eb` `Cargo.toml` bump for `cargo check --locked`; no dependency change.
- `PartialEq` derived on `AppSettings` (test support; plan only said Eq is not required), `#[allow(clippy::result_unit_err)]` on the pinned `HourlyRateDefaults::new -> Result<Self, ()>`, and `PORTABLE_SETTINGS_FILE_NAME` re-exported from `settings` (matches plan §3.7).
- `D1`–`D4` implementation verified against the pinned decisions except Finding 1 in D3; boot order, dual-write order (file → DB), cache commit point, error texts, gate independence, repaint classification, control inventory/order/labels, About line, and Task 2/3 boundaries match the spec and plan.
