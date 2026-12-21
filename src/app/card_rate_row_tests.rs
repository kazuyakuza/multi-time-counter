//! Egui-free tests for the pure card rate/total row builder (Task 3 R16.6).

use super::super::info_window_state::counted_cost;
use super::{rate_row_of, rate_row_text};
use crate::domain::{
    DomainError, InitialOffset, OffsetSegments, Timer, TimerStartRequest, UnixSeconds,
};

fn rated_timer(rate: Option<f64>) -> Timer {
    let initial_offset = InitialOffset::from_segments(OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    })
    .unwrap();
    Timer::start(
        TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: rate,
            initial_offset,
        },
        UnixSeconds::new(1_000),
    )
    .unwrap()
}

#[test]
fn rated_running_row_matches_the_pinned_format() {
    let timer = rated_timer(Some(25.0));
    assert_eq!(
        rate_row_text("¤", 25.0, counted_cost(&timer, UnixSeconds::new(2_800))),
        "Rate: ¤ 25.00/h — Total: ¤ 12.50"
    );
}

#[test]
fn zero_cost_still_formats_two_decimals() {
    let timer = rated_timer(Some(25.0));
    assert_eq!(
        rate_row_text("¤", 25.0, counted_cost(&timer, UnixSeconds::new(1_000))),
        "Rate: ¤ 25.00/h — Total: ¤ 0.00"
    );
}

#[test]
fn cost_error_renders_unavailable() {
    assert_eq!(
        rate_row_text("¤", 25.0, Err(DomainError::InvalidHourlyRate)),
        "Rate: ¤ 25.00/h — Total: unavailable"
    );
}

#[test]
fn absent_cost_renders_unavailable() {
    assert_eq!(
        rate_row_text("¤", 25.0, Ok(None)),
        "Rate: ¤ 25.00/h — Total: unavailable"
    );
}

#[test]
fn no_rate_timer_produces_no_row() {
    let timer = rated_timer(None);
    assert!(rate_row_of(&timer, UnixSeconds::new(2_800), "¤").is_none());
}

#[test]
fn symbol_is_display_only() {
    let timer = rated_timer(Some(25.0));
    let cost = counted_cost(&timer, UnixSeconds::new(2_800));
    assert_eq!(
        rate_row_text("$", 25.0, cost),
        "Rate: $ 25.00/h — Total: $ 12.50"
    );
}
