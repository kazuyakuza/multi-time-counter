//! In-memory tests for the transactional name/comment-only details update
//! (V79): editing in every state, blank normalization with ISO fallback in
//! every state, unknown-id failure, reload persistence, and byte-for-byte/
//! domain equality of every other field and ordered event list.

use super::fixtures::{at, open_repository, request};
use crate::domain::EventKind::{Paused, Resumed, Started, Stopped};
use crate::domain::{EventKind, HourlyRate, Timer, TimerState};
use crate::persistence::{StorageError, TimerDetailsUpdate, TimerUpdateError};

fn details_update(timer_id: i64, name: &str, comment: &str) -> TimerDetailsUpdate {
    TimerDetailsUpdate {
        timer_id,
        name: name.to_string(),
        comment: comment.to_string(),
    }
}

#[test]
fn update_details_edits_name_and_comment_while_running() {
    let timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    assert_eq!(loaded.name(), Some("After"));
    assert_eq!(loaded.comment(), Some("note"));
    assert_eq!(loaded.state(), TimerState::Running);
    assert_eq!(loaded.events().len(), 1);
    assert_eq!(loaded.events()[0].kind(), EventKind::Started);
    assert_eq!(loaded.started_at(), at(1000));
    assert_eq!(loaded.created_at(), at(1000));
    assert_eq!(loaded.timezone(), "Europe/Lisbon");
    assert!(loaded.hourly_rate().is_none());
}

#[test]
fn update_details_edits_name_and_comment_while_paused() {
    let mut timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    assert_eq!(loaded.name(), Some("After"));
    assert_eq!(loaded.comment(), Some("note"));
    assert_eq!(loaded.state(), TimerState::Paused);
    assert_eq!(loaded.events().len(), 2);
    assert_eq!(loaded.events()[0].kind(), EventKind::Started);
    assert_eq!(loaded.events()[1].kind(), EventKind::Paused);
}

#[test]
fn update_details_edits_name_and_comment_while_stopped() {
    let mut timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    timer.stop(at(1200)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    assert_eq!(loaded.name(), Some("After"));
    assert_eq!(loaded.comment(), Some("note"));
    assert_eq!(loaded.state(), TimerState::Stopped);
    assert_eq!(loaded.stopped_at(), Some(at(1200)));
    assert_eq!(loaded.events().len(), 3);
    let kinds: Vec<EventKind> = loaded.events().iter().map(|event| event.kind()).collect();
    assert_eq!(
        kinds,
        [EventKind::Started, EventKind::Paused, EventKind::Stopped]
    );
}

fn assert_blank_normalization(timer: Timer, expected_created_at: crate::domain::UnixSeconds) {
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();

    repository
        .update_details(details_update(id, "   ", ""))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    assert!(loaded.name().is_none());
    assert!(loaded.comment().is_none());
    assert_eq!(
        loaded.display_name(),
        crate::time::format_iso_utc(expected_created_at)
    );
}

#[test]
fn update_details_normalizes_blank_name_and_comment_while_running() {
    let timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    let created_at = timer.created_at();
    assert_blank_normalization(timer, created_at);
}

#[test]
fn update_details_normalizes_blank_name_and_comment_while_paused() {
    let mut timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    let created_at = timer.created_at();
    assert_blank_normalization(timer, created_at);
}

#[test]
fn update_details_normalizes_blank_name_and_comment_while_stopped() {
    let mut timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    timer.stop(at(1200)).unwrap();
    let created_at = timer.created_at();
    assert_blank_normalization(timer, created_at);
}

#[test]
fn update_details_preserves_every_other_field_and_event() {
    let timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    let mut expected = timer.clone();
    expected.rename(Some("After".to_string()));
    expected.set_comment(Some("note".to_string()));
    assert_eq!(&loaded, &expected);
}

#[test]
fn update_details_preserves_multicycle_events_while_paused() {
    let mut timer = Timer::start(request(Some("Before"), None, 5), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    timer.resume(at(1200)).unwrap();
    timer.pause(at(1300)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    let mut expected = timer.clone();
    expected.rename(Some("After".to_string()));
    expected.set_comment(Some("note".to_string()));
    assert_eq!(&loaded, &expected);
    let kinds: Vec<EventKind> = loaded.events().iter().map(|event| event.kind()).collect();
    assert_eq!(kinds, [Started, Paused, Resumed, Paused]);
}

#[test]
fn update_details_preserves_rate_and_multicycle_events_while_stopped() {
    let mut timer = Timer::start(request(Some("Before"), Some(25.5), 5), at(1000)).unwrap();
    timer.pause(at(1100)).unwrap();
    timer.resume(at(1200)).unwrap();
    timer.pause(at(1300)).unwrap();
    timer.resume(at(1400)).unwrap();
    timer.stop(at(1500)).unwrap();
    let mut repository = open_repository();
    let id = repository.save(&timer).unwrap();
    repository
        .update_details(details_update(id, "After", "note"))
        .unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap().into_timer();

    let mut expected = timer.clone();
    expected.rename(Some("After".to_string()));
    expected.set_comment(Some("note".to_string()));
    assert_eq!(&loaded, &expected);
    assert_eq!(loaded.hourly_rate(), HourlyRate::new(25.5).ok());
    let kinds: Vec<EventKind> = loaded.events().iter().map(|event| event.kind()).collect();
    assert_eq!(kinds, [Started, Paused, Resumed, Paused, Resumed, Stopped]);
}

#[test]
fn update_details_fails_for_an_unknown_id() {
    let timer = Timer::start(request(Some("Before"), None, 0), at(1000)).unwrap();
    let mut repository = open_repository();
    repository.save(&timer).unwrap();

    let result = repository.update_details(details_update(999, "After", "note"));
    assert!(matches!(
        result,
        Err(TimerUpdateError::Storage(StorageError::MissingRow { .. }))
    ));
}
