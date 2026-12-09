//! In-memory round-trip tests for full timer state.

use super::fixtures::{at, open_repository, request};
use crate::domain::{EventKind, HourlyRate, Timer, TimerState};

#[test]
fn lifecycle_timer_round_trips_every_field() {
    let mut expected =
        Timer::start(request(Some(" Invoice work "), Some(25.5), 10), at(1000)).unwrap();
    expected.set_comment(Some("draft".to_string()));
    expected.pause(at(700)).unwrap();
    expected.resume(at(800)).unwrap();
    expected.pause(at(900)).unwrap();
    expected.resume(at(1000)).unwrap();
    expected.stop(at(1100)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&expected).unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap();
    assert_eq!(loaded.id(), id);
    assert_eq!(loaded.timer(), &expected);
    assert_lifecycle_fields(loaded.timer());
    assert_lifecycle_events(loaded.timer());
}

fn assert_lifecycle_fields(timer: &Timer) {
    assert_eq!(timer.name(), Some("Invoice work"));
    assert_eq!(timer.comment(), Some("draft"));
    assert_eq!(timer.timezone(), "Europe/Lisbon");
    assert_eq!(timer.hourly_rate(), HourlyRate::new(25.5).ok());
    assert_eq!(timer.created_at(), at(1000));
    assert_eq!(timer.started_at(), at(400));
    assert_eq!(timer.stopped_at(), Some(at(1100)));
    assert_eq!(timer.state(), TimerState::Stopped);
    assert_eq!(timer.events().len(), 6);
}

fn assert_lifecycle_events(timer: &Timer) {
    let expected = [
        EventKind::Started,
        EventKind::Paused,
        EventKind::Resumed,
        EventKind::Paused,
        EventKind::Resumed,
        EventKind::Stopped,
    ];
    let actual: Vec<EventKind> = timer.events().iter().map(|event| event.kind()).collect();
    assert_eq!(actual, expected);
}

#[test]
fn running_timer_without_optional_fields_round_trips() {
    let timer = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap();
    assert_eq!(loaded.timer(), &timer);
    assert_eq!(loaded.timer().stopped_at(), None);
    assert_eq!(loaded.timer().hourly_rate(), None);
    assert_eq!(loaded.timer().name(), None);
    assert_eq!(loaded.timer().comment(), None);
    assert_eq!(loaded.timer().events().len(), 1);
}

#[test]
fn load_by_id_returns_none_for_unknown_id() {
    let repository = open_repository();
    assert!(repository.load_by_id(999).unwrap().is_none());
}

#[test]
fn save_returns_distinct_ids() {
    let mut repository = open_repository();
    let first = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let second = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let first_id = repository.save(&first).unwrap();
    let second_id = repository.save(&second).unwrap();
    assert_ne!(first_id, second_id);
}
