//! Shared fixtures for the `#[path]` children of `action_drain/settings.rs`
//! (cap-forced extraction from `settings_tests.rs`; mirrors
//! `pause_all_test_helpers.rs`). Real in-memory SQLite.

use rusqlite::Connection;

use crate::app::app_state::test_helpers;
use crate::domain::{InitialOffset, Timer, TimerStartRequest, UnixSeconds};
use crate::persistence::SettingsRepository;
use crate::settings::{AppSettingsStore, ExitBehavior, LayoutOrientation, SettingsUpdate};
use crate::time::SegmentVisibility;

use super::super::*;

pub(super) fn all_updates() -> Vec<SettingsUpdate> {
    vec![
        SettingsUpdate::SegmentVisibility(SegmentVisibility::new(true, false).unwrap()),
        SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
        SettingsUpdate::ExitBehavior(ExitBehavior::StopAll),
        SettingsUpdate::HourlyRateMode(true),
        SettingsUpdate::HourlyRateDefaults(
            crate::settings::HourlyRateDefaults::new("€", 5.0).unwrap(),
        ),
    ]
}

pub(super) fn assert_update_applied(state: &AppState, update: &SettingsUpdate) {
    match update {
        SettingsUpdate::SegmentVisibility(value) => {
            assert_eq!(state.settings().segment_visibility(), *value);
        }
        SettingsUpdate::LayoutOrientation(value) => {
            assert_eq!(state.settings().layout_orientation(), *value);
        }
        SettingsUpdate::ExitBehavior(value) => {
            assert_eq!(state.settings().exit_behavior(), *value);
        }
        SettingsUpdate::HourlyRateMode(value) => {
            assert_eq!(state.settings().hourly_rate_mode_enabled(), *value);
        }
        SettingsUpdate::HourlyRateDefaults(value) => {
            assert_eq!(state.settings().hourly_rate_defaults(), value);
        }
    }
}

pub(super) fn failing_settings_state() -> AppState {
    let mut connection = Connection::open_in_memory().unwrap();
    crate::persistence::apply_schema(&mut connection).unwrap();
    connection.execute_batch("PRAGMA query_only = ON;").unwrap();
    let repository = SettingsRepository::new(connection).unwrap();
    let settings_store =
        AppSettingsStore::boot(repository, test_helpers::fixture_portable_path()).unwrap();
    let mut sources = test_helpers::sources(test_helpers::in_memory_repository());
    sources.settings_store = settings_store;
    AppState::new(sources).unwrap()
}

pub(super) fn rated_state(amounts: &[f64]) -> AppState {
    let mut repository = test_helpers::in_memory_repository();
    for (index, amount) in amounts.iter().enumerate() {
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: "Europe/Lisbon".to_string(),
            hourly_rate: Some(*amount),
            initial_offset: InitialOffset::from_segments(test_helpers::zero_segments()).unwrap(),
        };
        let timer = Timer::start(request, UnixSeconds::new(1_000 + index as i64)).unwrap();
        repository.save(&timer).unwrap();
    }
    AppState::new(test_helpers::sources(repository)).unwrap()
}

pub(super) fn rate_snapshot(state: &AppState) -> Vec<(i64, Timer)> {
    state
        .active_timers_newest_first()
        .iter()
        .chain(state.stopped_timers().iter())
        .map(|stored| (stored.id(), stored.timer().clone()))
        .collect()
}
