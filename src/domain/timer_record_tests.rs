use super::*;

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn event(kind: EventKind, seconds: i64) -> TimerEvent {
    TimerEvent::new(kind, at(seconds))
}

fn record_with(state: TimerState, stopped_at: Option<i64>, events: Vec<TimerEvent>) -> TimerRecord {
    TimerRecord {
        name: None,
        comment: None,
        timezone: "UTC".to_string(),
        hourly_rate: None,
        created_at: at(1000),
        started_at: at(400),
        stopped_at: stopped_at.map(at),
        state,
        events,
    }
}

#[test]
fn running_record_with_pause_validates() {
    let record = record_with(
        TimerState::Paused,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
        ],
    );
    assert!(validate_record(&record).is_ok());
}

#[test]
fn stopped_record_without_stop_time_is_rejected() {
    let record = record_with(
        TimerState::Stopped,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Stopped, 700),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn running_record_with_stop_time_is_rejected() {
    let record = record_with(
        TimerState::Running,
        Some(700),
        vec![event(EventKind::Started, 400)],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn non_chronological_events_are_rejected() {
    let record = record_with(
        TimerState::Running,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
            event(EventKind::Resumed, 600),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn event_sequence_not_matching_state_is_rejected() {
    let record = record_with(
        TimerState::Running,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn first_event_must_be_started() {
    let record = record_with(
        TimerState::Running,
        None,
        vec![event(EventKind::Paused, 400)],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}
