use super::*;
use crate::domain::{InitialOffset, TimerStartRequest};

#[cfg(test)]
#[path = "info_window_lifecycle_tests.rs"]
mod lifecycle_tests;

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn started_timer_with(name: Option<&str>, comment: Option<&str>) -> Timer {
    Timer::start(
        TimerStartRequest {
            name: name.map(str::to_string),
            comment: comment.map(str::to_string),
            timezone: "UTC".to_string(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
        },
        at(1_000),
    )
    .unwrap()
}

#[test]
fn open_initializes_blank_drafts_for_an_unnamed_timer() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(None, None));
    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "");
    assert_eq!(session.comment_draft(), "");
    assert_ne!(session.timer().display_name(), "");
}

#[test]
fn open_initializes_drafts_from_the_stored_name_and_comment() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("Client A"), Some("draft")));
    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "Client A");
    assert_eq!(session.comment_draft(), "draft");
}

#[test]
fn open_is_idempotent_for_an_already_open_timer() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), None));
    {
        let session = windows.session_mut(1).unwrap();
        session.name_draft_mut().push_str("-dirty");
        session.comment_draft_mut().push_str("note");
    }
    windows.record_save_error(1, "boom".to_string());
    let snapshot_before = windows.session_mut(1).unwrap().timer().display_name();

    windows.open_timer(1, started_timer_with(Some("B"), None));

    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "A-dirty");
    assert_eq!(session.comment_draft(), "note");
    assert_eq!(session.save_error(), Some("boom"));
    assert_eq!(session.timer().display_name(), snapshot_before);
    assert_eq!(windows.open_session_ids(), vec![1]);
}

#[test]
fn opening_another_timer_leaves_existing_windows_open() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), None));
    windows.open_timer(2, started_timer_with(Some("B"), None));
    assert!(windows.is_open(1));
    assert!(windows.is_open(2));
    assert_eq!(windows.session_mut(1).unwrap().name_draft(), "A");
    assert_eq!(windows.session_mut(2).unwrap().name_draft(), "B");
}

#[test]
fn close_discards_drafts_and_error() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), Some("orig")));
    {
        let session = windows.session_mut(1).unwrap();
        session.name_draft_mut().clear();
        session.name_draft_mut().push_str("dirty");
    }
    windows.record_save_error(1, "boom".to_string());
    assert!(windows.is_open(1));

    windows.close(1);
    assert!(!windows.is_open(1));

    windows.open_timer(1, started_timer_with(Some("A"), Some("orig")));
    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "A");
    assert_eq!(session.comment_draft(), "orig");
    assert_eq!(session.save_error(), None);
}

#[test]
fn refresh_snapshot_replaces_the_presentation_snapshot() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), None));
    windows.refresh_snapshot(1, started_timer_with(Some("B"), None));
    assert_eq!(windows.session_mut(1).unwrap().timer().display_name(), "B");
}

#[test]
fn refresh_snapshot_preserves_dirty_drafts_and_error() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), None));
    windows
        .session_mut(1)
        .unwrap()
        .name_draft_mut()
        .push_str("-dirty");
    windows.record_save_error(1, "boom".to_string());

    windows.refresh_snapshot(1, started_timer_with(Some("B"), None));

    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "A-dirty");
    assert_eq!(session.save_error(), Some("boom"));
    assert_eq!(session.timer().display_name(), "B");
}

#[test]
fn reconcile_saved_drafts_adopts_canonical_values_and_clears_error() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), None));
    windows
        .session_mut(1)
        .unwrap()
        .name_draft_mut()
        .push_str("-dirty");
    windows.record_save_error(1, "boom".to_string());

    let canonical = started_timer_with(Some("  A  "), Some("  note  "));
    windows.refresh_snapshot(1, canonical);
    windows.reconcile_saved_drafts(1);

    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.name_draft(), "A");
    assert_eq!(session.comment_draft(), "note");
    assert_eq!(session.save_error(), None);
}

#[test]
fn close_absent_closes_only_genuinely_absent_ids() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(None, None));
    windows.open_timer(2, started_timer_with(None, None));
    windows.open_timer(3, started_timer_with(None, None));

    windows.close_absent(&[1, 3]);

    assert!(windows.is_open(1));
    assert!(!windows.is_open(2));
    assert!(windows.is_open(3));
    assert_eq!(windows.open_session_ids(), vec![1, 3]);
}

#[test]
fn record_save_error_keeps_the_window_open_and_stores_the_text() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(None, None));

    windows.record_save_error(1, "storage failure: missing timer row".to_string());

    assert!(windows.is_open(1));
    assert_eq!(
        windows.session_mut(1).unwrap().save_error(),
        Some("storage failure: missing timer row")
    );
}

#[test]
fn record_save_error_ignores_unknown_ids() {
    let mut windows = InfoWindows::default();
    windows.record_save_error(999, "boom".to_string());
    assert!(!windows.is_open(999));
    assert!(windows.open_session_ids().is_empty());
}
