//! Egui-free lifecycle-sync session tests (FE-03/V78): a real pause, resume
//! or stop snapshot replaces the presentation snapshot while the session,
//! both raw drafts and the recorded save error survive byte-for-byte.

use super::super::{InfoWindows, Timer, UnixSeconds};
use super::{at, started_timer_with};
use crate::domain::{EventKind, TimerEvent, TimerState};

fn dirty_lifecycle_session() -> InfoWindows {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(Some("A"), Some("orig")));
    windows
        .session_mut(1)
        .unwrap()
        .name_draft_mut()
        .push_str("-dirty");
    windows
        .session_mut(1)
        .unwrap()
        .comment_draft_mut()
        .push_str("-dirty");
    windows.record_save_error(1, "boom".to_string());
    windows
}

fn assert_lifecycle_session(
    windows: &mut InfoWindows,
    expected: (TimerState, Option<UnixSeconds>, &[EventKind]),
) {
    assert!(windows.is_open(1));
    let session = windows.session_mut(1).unwrap();
    assert_eq!(session.timer().state(), expected.0);
    assert_eq!(session.timer().stopped_at(), expected.1);
    let kinds: Vec<EventKind> = session
        .timer()
        .events()
        .iter()
        .map(TimerEvent::kind)
        .collect();
    assert_eq!(kinds.as_slice(), expected.2);
    assert_eq!(session.name_draft(), "A-dirty");
    assert_eq!(session.comment_draft(), "orig-dirty");
    assert_eq!(session.save_error(), Some("boom"));
}

#[test]
fn refresh_after_pause_preserves_drafts_error_and_session() {
    let mut timer: Timer = started_timer_with(Some("A"), Some("orig"));
    timer.pause(at(1_100)).unwrap();
    let mut windows = dirty_lifecycle_session();
    windows.refresh_snapshot(1, timer);
    let kinds = [EventKind::Started, EventKind::Paused];
    assert_lifecycle_session(&mut windows, (TimerState::Paused, None, &kinds));
}

#[test]
fn refresh_after_resume_preserves_drafts_error_and_session() {
    let mut timer: Timer = started_timer_with(Some("A"), Some("orig"));
    timer.pause(at(1_100)).unwrap();
    timer.resume(at(1_200)).unwrap();
    let mut windows = dirty_lifecycle_session();
    windows.refresh_snapshot(1, timer);
    let kinds = [EventKind::Started, EventKind::Paused, EventKind::Resumed];
    assert_lifecycle_session(&mut windows, (TimerState::Running, None, &kinds));
}

#[test]
fn refresh_after_stop_preserves_drafts_error_and_session() {
    let mut timer: Timer = started_timer_with(Some("A"), Some("orig"));
    timer.pause(at(1_100)).unwrap();
    timer.stop(at(1_200)).unwrap();
    let mut windows = dirty_lifecycle_session();
    windows.refresh_snapshot(1, timer);
    let kinds = [EventKind::Started, EventKind::Paused, EventKind::Stopped];
    assert_lifecycle_session(&mut windows, (TimerState::Stopped, Some(at(1_200)), &kinds));
}
