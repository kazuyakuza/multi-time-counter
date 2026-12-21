//! Hourly-defaults draft reconciliation and rated-timer preservation tests
//! (second `#[path]` child of `action_drain/settings.rs`, split for file cap).

use crate::domain::{TimerAction, UnixSeconds};
use crate::persistence::TimerTransition;
use crate::settings::{ExitBehavior, SettingsUpdate};
use crate::time::SegmentVisibility;

use super::super::pause_all_test_helpers::local_state;
use super::super::*;
use super::settings_test_helpers::{rate_snapshot, rated_state};
use super::*;

#[test]
fn hourly_defaults_success_reconciles_only_defaults_drafts() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    session.set_symbol_draft("  € ".to_string());
    session.set_rate_draft(7.5);
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::HourlyRateMode(true)
    }]));
    assert_eq!(drain.settings_session.symbol_draft(), "  € ");
    assert_eq!(drain.settings_session.rate_draft(), 7.5);
    let candidate = drain.settings_session.defaults_candidate().unwrap();
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::HourlyRateDefaults(candidate)
    }]));
    assert_eq!(drain.settings_session.symbol_draft(), "€");
    assert_eq!(drain.settings_session.rate_draft(), 7.5);
}

#[test]
fn hourly_mode_toggle_preserves_existing_timer_rates() {
    let mut state = rated_state(&[10.0, 20.0]);
    let first_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id: first_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(2_000),
        })
        .unwrap();
    let before = rate_snapshot(&state);
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    for enabled in [true, false] {
        assert!(drain.drain(vec![TabAction::UpdateSettings {
            update: SettingsUpdate::HourlyRateMode(enabled)
        }]));
    }
    assert_eq!(rate_snapshot(drain.app_state), before);
}

#[test]
fn settings_actions_are_granular_in_queue_order() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![
        TabAction::UpdateSettings {
            update: SettingsUpdate::SegmentVisibility(SegmentVisibility::new(true, false).unwrap())
        },
        TabAction::UpdateSettings {
            update: SettingsUpdate::ExitBehavior(ExitBehavior::Close)
        },
    ]));
    assert_eq!(
        drain.app_state.settings().segment_visibility(),
        SegmentVisibility::new(true, false).unwrap()
    );
    assert_eq!(
        drain.app_state.settings().exit_behavior(),
        ExitBehavior::Close
    );
}

#[test]
fn defaults_save_success_reconciles_the_creation_rate_draft() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    session.set_symbol_draft("  € ".to_string());
    session.set_rate_draft(7.5);
    let candidate = session.defaults_candidate().unwrap();
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    rate_draft.set_use_rate(false);
    *rate_draft.rate_value_mut() = 99.0;
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::HourlyRateDefaults(candidate)
    }]));
    assert_eq!(drain.creation_rate_draft.rate_value(), 7.5);
    assert!(!drain.creation_rate_draft.use_rate());
}

#[test]
fn mode_toggle_never_touches_the_creation_draft() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    rate_draft.set_use_rate(false);
    *rate_draft.rate_value_mut() = 9.9;
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    for enabled in [true, false] {
        assert!(drain.drain(vec![TabAction::UpdateSettings {
            update: SettingsUpdate::HourlyRateMode(enabled)
        }]));
    }
    assert!(!drain.creation_rate_draft.use_rate());
    assert_eq!(drain.creation_rate_draft.rate_value(), 9.9);
}
