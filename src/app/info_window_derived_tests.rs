use super::*;
use crate::domain::{InitialOffset, TimerStartRequest};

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

fn started_timer_with_rate(rate: f64) -> Timer {
    Timer::start(
        TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: Some(rate),
            initial_offset: InitialOffset::zero(),
        },
        at(1_000),
    )
    .unwrap()
}

#[test]
fn pause_resume_events_lists_all_and_only_pause_resume_events_in_order() {
    let mut timer = started_timer_with(None, None);
    timer.pause(at(1_100)).unwrap();
    timer.resume(at(1_200)).unwrap();
    timer.pause(at(1_300)).unwrap();
    timer.resume(at(1_400)).unwrap();
    timer.stop(at(1_500)).unwrap();
    let mut windows = InfoWindows::default();
    windows.open_timer(1, timer);

    let events: Vec<_> = windows
        .session_mut(1)
        .unwrap()
        .pause_resume_events()
        .collect();
    let kinds: Vec<EventKind> = events.iter().map(|event| event.kind()).collect();
    let ats: Vec<UnixSeconds> = events.iter().map(|event| event.at()).collect();

    assert_eq!(
        kinds,
        [
            EventKind::Paused,
            EventKind::Resumed,
            EventKind::Paused,
            EventKind::Resumed,
        ]
    );
    assert_eq!(ats, [at(1_100), at(1_200), at(1_300), at(1_400)]);
}

#[test]
fn pause_resume_events_is_empty_without_pause_resume_cycles() {
    let mut windows = InfoWindows::default();
    windows.open_timer(1, started_timer_with(None, None));
    assert_eq!(
        windows
            .session_mut(1)
            .unwrap()
            .pause_resume_events()
            .count(),
        0
    );
}

#[test]
fn counted_cost_without_rate_is_none() {
    let timer = started_timer_with(None, None);
    assert_eq!(counted_cost(&timer, at(2_000)), Ok(None));
}

#[test]
fn counted_cost_zero_rate_is_zero() {
    let timer = started_timer_with_rate(0.0);
    assert_eq!(counted_cost(&timer, at(2_000)), Ok(Some(0.0)));
}

#[test]
fn counted_cost_running_follows_frame_now() {
    let timer = started_timer_with_rate(25.5);
    assert_eq!(counted_cost(&timer, at(4_600)), Ok(Some(25.5)));
}

#[test]
fn counted_cost_is_frozen_when_paused_and_when_stopped() {
    let mut paused = started_timer_with_rate(25.5);
    paused.pause(at(2_800)).unwrap();
    assert_eq!(counted_cost(&paused, at(9_999)), Ok(Some(12.75)));
    assert_eq!(
        counted_cost(&paused, at(9_999)),
        counted_cost(&paused, at(2_800))
    );

    let mut stopped = started_timer_with_rate(25.5);
    stopped.stop(at(4_600)).unwrap();
    let frozen = counted_cost(&stopped, at(4_600));
    assert_eq!(frozen, Ok(Some(25.5)));
    assert_eq!(counted_cost(&stopped, at(9_999)), frozen);
}

#[test]
fn counted_cost_propagates_elapsed_errors() {
    let timer = started_timer_with_rate(25.5);
    assert!(matches!(
        counted_cost(&timer, at(999)),
        Err(DomainError::EndBeforeStart { .. })
    ));
}
