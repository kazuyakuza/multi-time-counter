use super::*;
use crate::domain::{DomainError, HourlyRate, InitialOffset, TimerStartRequest};

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn started_timer_at(now_seconds: i64) -> Timer {
    let request = TimerStartRequest {
        name: None,
        comment: None,
        timezone: " Europe/Lisbon ".to_string(),
        hourly_rate: Some(25.5),
        initial_offset: InitialOffset::zero(),
    };
    Timer::start(request, at(now_seconds)).unwrap()
}

#[test]
fn name_and_comment_are_editable_while_running() {
    let mut timer = started_timer_at(1000);
    timer.rename(Some("Client A".to_string()));
    timer.set_comment(Some("draft".to_string()));
    assert_eq!(timer.name(), Some("Client A"));
    assert_eq!(timer.comment(), Some("draft"));
    assert_eq!(timer.state(), TimerState::Running);
}

#[test]
fn name_and_comment_are_editable_while_paused() {
    let mut timer = started_timer_at(1000);
    assert_eq!(timer.pause(at(1100)), Ok(()));
    timer.rename(Some("Client B".to_string()));
    timer.set_comment(Some("paused note".to_string()));
    assert_eq!(timer.name(), Some("Client B"));
    assert_eq!(timer.comment(), Some("paused note"));
    assert_eq!(timer.state(), TimerState::Paused);
}

#[test]
fn name_and_comment_are_editable_after_stop() {
    let mut timer = started_timer_at(1000);
    assert_eq!(timer.stop(at(1200)), Ok(()));
    timer.rename(Some("Client C".to_string()));
    timer.set_comment(Some("final".to_string()));
    assert_eq!(timer.name(), Some("Client C"));
    assert_eq!(timer.comment(), Some("final"));
    assert_eq!(timer.state(), TimerState::Stopped);
    assert_eq!(timer.stopped_at(), Some(at(1200)));
}

#[test]
fn blank_name_and_comment_normalize_to_none_after_edit() {
    let mut timer = started_timer_at(0);
    timer.rename(Some("First".to_string()));
    timer.rename(Some("   ".to_string()));
    timer.set_comment(Some("note".to_string()));
    timer.set_comment(Some("".to_string()));
    assert_eq!(timer.name(), None);
    assert_eq!(timer.comment(), None);
    assert_eq!(timer.display_name(), "1970-01-01T00:00:00Z");
}

#[test]
fn stop_freezes_events_stop_time_rate_and_timezone() {
    let mut timer = started_timer_at(1000);
    assert_eq!(timer.stop(at(1500)), Ok(()));
    let before = timer.clone();
    assert_eq!(
        timer.pause(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Pause
        })
    );
    assert_eq!(
        timer.resume(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Resume
        })
    );
    assert_eq!(
        timer.stop(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Stop
        })
    );
    timer.rename(Some("Changed".to_string()));
    timer.set_comment(Some("changed".to_string()));
    assert_eq!(timer.events(), before.events());
    assert_eq!(timer.events().len(), 2);
    assert_eq!(timer.stopped_at(), Some(at(1500)));
    assert_eq!(timer.state(), TimerState::Stopped);
    assert_eq!(timer.started_at(), before.started_at());
    assert_eq!(timer.timezone(), "Europe/Lisbon");
    assert_eq!(timer.hourly_rate(), HourlyRate::new(25.5).ok());
}

#[test]
fn rename_and_comment_leave_rate_timezone_and_events_untouched_while_running() {
    let mut timer = started_timer_at(1000);
    let before = timer.clone();
    timer.rename(Some("X".to_string()));
    timer.set_comment(Some("Y".to_string()));
    assert_eq!(timer.events(), before.events());
    assert_eq!(timer.hourly_rate(), before.hourly_rate());
    assert_eq!(timer.timezone(), before.timezone());
    assert_eq!(timer.state(), TimerState::Running);
}
