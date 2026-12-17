//! Settings drain integration tests via a `#[path]` child of
//! `action_drain/settings.rs`: cached updates, exit-copy refresh, error path,
//! draft reconciliation and rated-timer preservation. Real in-memory SQLite.

use rusqlite::Connection;

use crate::app::app_state::test_helpers;
use crate::domain::{InitialOffset, Timer, TimerStartRequest, UnixSeconds};
use crate::persistence::SettingsRepository;
use crate::settings::{
    AppSettingsStore, ExitBehavior, LayoutOrientation, SettingsError, SettingsUpdate,
};
use crate::time::SegmentVisibility;

use super::super::pause_all_test_helpers::{create_running, event_kinds, local_state, running_ids};
use super::super::*;
use super::*;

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

#[test]
fn accepted_settings_updates_persist_and_require_repaint() {
    for update in all_updates() {
        let mut state = local_state();
        let timer_id = create_running(&mut state, UnixSeconds::new(1_000));
        let events_before = event_kinds(&state, timer_id);
        let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
        let mut exit_copy = state.exit_behavior();
        let mut draft = InitialTimeDraft::default();
        let mut windows = InfoWindows::default();
        let mut dialog = HistoryRestoreDialogState::default();
        let mut drain = ActionDrain {
            app_state: &mut state,
            initial_time_draft: &mut draft,
            info_windows: &mut windows,
            history_restore_dialog: &mut dialog,
            settings_session: &mut session,
            exit_behavior: &mut exit_copy,
        };
        assert!(drain.drain(vec![TabAction::UpdateSettings {
            update: update.clone()
        }]));
        assert_update_applied(drain.app_state, &update);
        assert_eq!(event_kinds(drain.app_state, timer_id), events_before);
        assert!(!drain.drain(Vec::new()));
    }
}

#[test]
fn exit_behavior_success_refreshes_shell_copy_and_failure_preserves_it() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    assert_eq!(exit_copy, ExitBehavior::Notify);
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::ExitBehavior(ExitBehavior::StopAll)
    }]));
    assert_eq!(exit_copy, ExitBehavior::StopAll);
    let mut failed_state = failing_settings_state();
    let mut failed_session = SettingsSession::new(failed_state.settings().hourly_rate_defaults());
    let mut failed_copy = failed_state.exit_behavior();
    let mut failed_drain = ActionDrain {
        app_state: &mut failed_state,
        initial_time_draft: &mut InitialTimeDraft::default(),
        info_windows: &mut InfoWindows::default(),
        history_restore_dialog: &mut HistoryRestoreDialogState::default(),
        settings_session: &mut failed_session,
        exit_behavior: &mut failed_copy,
    };
    assert!(failed_drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::ExitBehavior(ExitBehavior::Close)
    }]));
    assert_eq!(failed_copy, ExitBehavior::Notify);
}

#[test]
fn settings_failure_records_error_and_requires_followup() {
    let mut state = failing_settings_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_000));
    let events_before = event_kinds(&state, timer_id);
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    session.set_symbol_draft("  € ".to_string());
    session.set_rate_draft(7.5);
    let mut exit_copy = state.exit_behavior();
    let ids_before = running_ids(&state);
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::HourlyRateMode(true)
    }]));
    let mut expected_connection = Connection::open_in_memory().unwrap();
    crate::persistence::apply_schema(&mut expected_connection).unwrap();
    expected_connection
        .execute_batch("PRAGMA query_only = ON;")
        .unwrap();
    let mut expected_repository = SettingsRepository::new(expected_connection).unwrap();
    let expected_error = SettingsError::DatabaseWrite(
        expected_repository
            .set("exit.behavior", "close")
            .unwrap_err(),
    )
    .to_string();
    assert_eq!(
        drain.settings_session.error(),
        Some(expected_error.as_str())
    );
    assert!(!drain.app_state.settings().hourly_rate_mode_enabled());
    assert_eq!(running_ids(drain.app_state), ids_before);
    assert_eq!(event_kinds(drain.app_state, timer_id), events_before);
    assert_eq!(drain.settings_session.symbol_draft(), "  € ");
    assert_eq!(drain.settings_session.rate_draft(), 7.5);
    assert!(!drain.drain(Vec::new()));
}
