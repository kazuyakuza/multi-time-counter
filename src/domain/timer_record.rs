//! Rehydration record and validation for stored timers.

use crate::domain::{DomainError, EventKind, TimerAction, TimerEvent, TimerState, UnixSeconds};

/// Rehydration DTO carrying one timer row and its ordered event log. Public
/// fields are the DTO exception to the private-members rule, as in
/// `TimerStartRequest`.
#[derive(Debug, Clone, PartialEq)]
pub struct TimerRecord {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub timezone: String,
    pub hourly_rate: Option<f64>,
    pub created_at: UnixSeconds,
    pub started_at: UnixSeconds,
    pub stopped_at: Option<UnixSeconds>,
    pub state: TimerState,
    pub events: Vec<TimerEvent>,
}

/// Validates a record against the rules a live `Timer` obeys: timestamps are
/// ordered, a stop time exists only for the `Stopped` state, and replaying the
/// event log from its start event must land on the stored state.
pub(super) fn validate_record(record: &TimerRecord) -> Result<(), DomainError> {
    ensure_timestamps_are_ordered(record)?;
    ensure_stop_time_matches_state(record)?;
    ensure_events_replay_to_state(record)
}

fn ensure_timestamps_are_ordered(record: &TimerRecord) -> Result<(), DomainError> {
    match (
        record.created_at >= record.started_at,
        events_are_chronological(&record.events),
    ) {
        (true, true) => Ok(()),
        _ => Err(DomainError::InconsistentTimerRecord),
    }
}

fn events_are_chronological(events: &[TimerEvent]) -> bool {
    events.windows(2).all(|pair| match pair {
        [previous, next] => previous.at() <= next.at(),
        _ => false,
    })
}

fn ensure_stop_time_matches_state(record: &TimerRecord) -> Result<(), DomainError> {
    match (record.state, record.stopped_at, record.events.last()) {
        (TimerState::Stopped, Some(stopped_at), Some(last_event))
            if last_event.at() == stopped_at =>
        {
            Ok(())
        }
        (TimerState::Stopped, _, _) => Err(DomainError::InconsistentTimerRecord),
        (_, None, _) => Ok(()),
        _ => Err(DomainError::InconsistentTimerRecord),
    }
}

fn ensure_events_replay_to_state(record: &TimerRecord) -> Result<(), DomainError> {
    ensure_starts_with_start_event(record)?;
    match replayed_state(&record.events) {
        Some(state) if state == record.state => Ok(()),
        _ => Err(DomainError::InconsistentTimerRecord),
    }
}

fn ensure_starts_with_start_event(record: &TimerRecord) -> Result<(), DomainError> {
    match record.events.first() {
        Some(first_event) if is_start_event(first_event, record.started_at) => Ok(()),
        _ => Err(DomainError::InconsistentTimerRecord),
    }
}

fn is_start_event(event: &TimerEvent, started_at: UnixSeconds) -> bool {
    match event.kind() {
        EventKind::Started => event.at() == started_at,
        _ => false,
    }
}

fn replayed_state(events: &[TimerEvent]) -> Option<TimerState> {
    events
        .iter()
        .skip(1)
        .try_fold(TimerState::Running, |state, event| {
            state.after_action(action_for_event(event.kind())?)
        })
}

fn action_for_event(kind: EventKind) -> Option<TimerAction> {
    match kind {
        EventKind::Started => None,
        EventKind::Paused => Some(TimerAction::Pause),
        EventKind::Resumed => Some(TimerAction::Resume),
        EventKind::Stopped => Some(TimerAction::Stop),
    }
}

#[cfg(test)]
#[path = "timer_record_tests.rs"]
mod tests;
