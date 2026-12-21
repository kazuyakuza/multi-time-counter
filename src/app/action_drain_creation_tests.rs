//! Rated-create drain integration tests (Task 3 R16.4): payload reaches the
//! domain, both creation drafts reset only on success, and failures preserve
//! both drafts byte-for-byte. Real in-memory SQLite, no egui context.

use super::pause_all_test_helpers::local_state;
use super::*;
use crate::app::app_state::test_helpers::zero_segments;
use crate::domain::OffsetSegments;

fn dirty_drafts() -> (InitialTimeDraft, CreationRateDraft) {
    let mut initial_draft = InitialTimeDraft::default();
    initial_draft.segments_mut().hours = 3;
    let mut rate_draft = CreationRateDraft::new(0.0);
    rate_draft.set_use_rate(false);
    *rate_draft.rate_value_mut() = 9.9;
    (initial_draft, rate_draft)
}

#[test]
fn rated_create_reaches_the_domain() {
    let mut state = local_state();
    let mut initial_draft = InitialTimeDraft::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut initial_draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::CreateTimer {
        initial_segments: zero_segments(),
        hourly_rate: Some(40.0),
    }]));
    let rate = drain.app_state.active_timers_newest_first()[0]
        .timer()
        .hourly_rate()
        .unwrap();
    assert_eq!(rate.amount(), 40.0);
    assert!(drain.creation_rate_draft.use_rate());
    assert_eq!(drain.creation_rate_draft.rate_value(), 0.0);
    assert_eq!(drain.initial_time_draft.segments(), zero_segments());
}

#[test]
fn create_timer_success_resets_both_drafts() {
    let mut state = local_state();
    let (mut initial_draft, mut rate_draft) = dirty_drafts();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut initial_draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::CreateTimer {
        initial_segments: zero_segments(),
        hourly_rate: Some(7.0),
    }]));
    assert!(drain.creation_rate_draft.use_rate());
    assert_eq!(drain.creation_rate_draft.rate_value(), 0.0);
    assert_eq!(drain.initial_time_draft.segments(), zero_segments());
}

#[test]
fn create_timer_failure_preserves_both_drafts() {
    let mut state = local_state();
    let (mut initial_draft, mut rate_draft) = dirty_drafts();
    let dirty_segments = initial_draft.segments();
    let invalid_segments = OffsetSegments {
        hours: 0,
        minutes: 60,
        seconds: 0,
    };
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut initial_draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(!drain.drain(vec![TabAction::CreateTimer {
        initial_segments: invalid_segments,
        hourly_rate: Some(7.0),
    }]));
    assert!(!drain.creation_rate_draft.use_rate());
    assert_eq!(drain.creation_rate_draft.rate_value(), 9.9);
    assert_eq!(drain.initial_time_draft.segments(), dirty_segments);
}
