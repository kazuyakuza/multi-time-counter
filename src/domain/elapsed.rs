use std::cmp::Ordering;

use crate::domain::{DomainError, EventKind, Timer, TimerEvent, TimerState, UnixSeconds};

/// Elapsed time is derived solely from stored timestamps and events.
pub fn elapsed_seconds(timer: &Timer, now: UnixSeconds) -> Result<i64, DomainError> {
    let end = reference_end(timer, now);
    match end.cmp(&timer.started_at()) {
        Ordering::Less => Err(DomainError::EndBeforeStart {
            start: timer.started_at(),
            end,
        }),
        Ordering::Equal | Ordering::Greater => {
            Ok(end.seconds_since(timer.started_at()) - paused_seconds(timer.events(), end))
        }
    }
}

/// A paused timer is frozen at its last event, so closing the app cannot add time.
fn reference_end(timer: &Timer, now: UnixSeconds) -> UnixSeconds {
    match (timer.stopped_at(), timer.state()) {
        (Some(stopped_at), _) => stopped_at,
        (None, TimerState::Paused) => last_event_at(timer),
        _ => now,
    }
}

fn last_event_at(timer: &Timer) -> UnixSeconds {
    timer
        .events()
        .last()
        .map_or(timer.started_at(), |event| event.at())
}

fn paused_seconds(events: &[TimerEvent], end: UnixSeconds) -> i64 {
    events
        .iter()
        .enumerate()
        .filter(|(_, event)| event.kind() == EventKind::Paused)
        .map(|(index, event)| {
            let span_end = events
                .get(index + 1)
                .map(|next_event| next_event.at())
                .unwrap_or(end);
            pause_span_seconds(event.at(), span_end)
        })
        .sum()
}

fn pause_span_seconds(pause_at: UnixSeconds, span_end: UnixSeconds) -> i64 {
    span_end.seconds_since(pause_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{InitialOffset, OffsetSegments, TimerStartRequest};

    fn at(seconds: i64) -> UnixSeconds {
        UnixSeconds::new(seconds)
    }

    fn started_timer_at(now: UnixSeconds, offset: InitialOffset) -> Timer {
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: None,
            initial_offset: offset,
        };
        Timer::start(request, now).unwrap()
    }

    fn started_timer(offset: InitialOffset) -> Timer {
        started_timer_at(at(1_000), offset)
    }

    #[test]
    fn running_timer_counts_to_now() {
        let timer = started_timer(InitialOffset::zero());
        assert_eq!(elapsed_seconds(&timer, at(1_600)), Ok(600));
    }

    #[test]
    fn paused_timer_is_frozen_at_pause_time() {
        let mut timer = started_timer(InitialOffset::zero());
        assert_eq!(timer.pause(at(1_200)), Ok(()));
        assert_eq!(elapsed_seconds(&timer, at(1_500)), Ok(200));
        assert_eq!(elapsed_seconds(&timer, at(9_999)), Ok(200));
    }

    #[test]
    fn completed_pause_span_is_excluded() {
        let mut timer = started_timer(InitialOffset::zero());
        assert_eq!(timer.pause(at(1_200)), Ok(()));
        assert_eq!(timer.resume(at(1_400)), Ok(()));
        assert_eq!(timer.stop(at(1_700)), Ok(()));
        assert_eq!(elapsed_seconds(&timer, at(1_700)), Ok(500));
    }

    #[test]
    fn multiple_pause_cycles_are_all_excluded() {
        let mut timer = started_timer_at(at(0), InitialOffset::zero());
        assert_eq!(timer.pause(at(100)), Ok(()));
        assert_eq!(timer.resume(at(150)), Ok(()));
        assert_eq!(timer.pause(at(300)), Ok(()));
        assert_eq!(timer.resume(at(350)), Ok(()));
        assert_eq!(timer.stop(at(400)), Ok(()));
        assert_eq!(elapsed_seconds(&timer, at(400)), Ok(300));
    }

    #[test]
    fn backdated_start_includes_the_offset() {
        let offset = InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: 10,
            seconds: 0,
        })
        .unwrap();
        let mut timer = started_timer(offset);
        assert_eq!(timer.started_at(), at(400));
        assert_eq!(timer.stop(at(1_000)), Ok(()));
        assert_eq!(elapsed_seconds(&timer, at(1_000)), Ok(600));
    }

    #[test]
    fn stopped_timer_ignores_now() {
        let mut timer = started_timer(InitialOffset::zero());
        assert_eq!(timer.stop(at(1_500)), Ok(()));
        assert_eq!(
            elapsed_seconds(&timer, at(99_999)),
            elapsed_seconds(&timer, at(1))
        );
    }

    #[test]
    fn end_before_start_is_rejected() {
        let timer = started_timer(InitialOffset::zero());
        assert_eq!(
            elapsed_seconds(&timer, at(999)),
            Err(DomainError::EndBeforeStart {
                start: at(1_000),
                end: at(999)
            })
        );
    }

    #[test]
    fn backdated_start_with_pause_cycle_excludes_pause() {
        let offset = InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: 10,
            seconds: 0,
        })
        .unwrap();
        let mut timer = started_timer(offset);
        assert_eq!(timer.pause(at(700)), Ok(()));
        assert_eq!(timer.resume(at(800)), Ok(()));
        assert_eq!(timer.stop(at(1_000)), Ok(()));
        assert_eq!(timer.started_at(), at(400));
        assert_eq!(elapsed_seconds(&timer, at(1_000)), Ok(500));
    }

    #[test]
    fn paused_timer_after_two_cycles_stays_frozen() {
        let mut timer = started_timer_at(at(0), InitialOffset::zero());
        assert_eq!(timer.pause(at(100)), Ok(()));
        assert_eq!(timer.resume(at(150)), Ok(()));
        assert_eq!(timer.pause(at(300)), Ok(()));
        assert_eq!(elapsed_seconds(&timer, at(300)), Ok(250));
        assert_eq!(elapsed_seconds(&timer, at(9_999)), Ok(250));
    }
}
