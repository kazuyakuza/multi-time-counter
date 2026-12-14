//! egui-free window sizing: the vertical/horizontal content-fit formulas,
//! the orientation minima (resize guards), the floor/monitor-cap pipeline
//! and the launch-size selection (restored geometry first, content estimate
//! as fallback). Constants live in `style.rs`. The shell applies the fit
//! once on the first frame; the reusable path is the Wave 5
//! orientation-switch hook. No eframe/egui imports here (spec V16).

use super::style;

/// Window list orientation. The app currently starts in `Vertical`; Wave 5
/// will update the shell's orientation before a layout switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowOrientation {
    Vertical,
    #[allow(dead_code)]
    Horizontal,
}

/// Active (running ∪ paused) and stopped timer counts for a fit estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerCounts {
    pub active: usize,
    pub stopped: usize,
}

/// Input for the launch size: an optional restored inner size (from the
/// persisted geometry) plus the current timer counts.
#[derive(Clone, Copy, Debug)]
pub struct LaunchInput {
    pub restored_inner_size: Option<(f32, f32)>,
    pub counts: TimerCounts,
}

/// Orientation plus the known monitor size driving the floor/cap pipeline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraints {
    pub orientation: WindowOrientation,
    pub screen: Option<(f32, f32)>,
}

/// Raw vertical fit before floor/cap: card width plus chrome, and the fixed
/// chrome allowance plus the larger list's stack height (spec R11).
pub fn vertical_content_size(counts: TimerCounts) -> (f32, f32) {
    let count = larger_count(counts);
    (
        style::CARD_WIDTH_TARGET + style::WINDOW_HORIZONTAL_CHROME,
        style::WINDOW_VERTICAL_CHROME + stack_height(count),
    )
}

/// Raw horizontal fit before floor/cap: chrome plus the larger list's row
/// width, and the fixed card height plus chrome (spec R12).
pub fn horizontal_content_size(counts: TimerCounts) -> (f32, f32) {
    let count = larger_count(counts);
    (
        style::WINDOW_HORIZONTAL_CHROME + row_width(count),
        style::CARD_HEIGHT_ESTIMATE + style::WINDOW_VERTICAL_CHROME,
    )
}

/// Content fit dispatched by orientation (raw, before floor/cap).
pub fn content_size(orientation: WindowOrientation, counts: TimerCounts) -> (f32, f32) {
    match orientation {
        WindowOrientation::Vertical => vertical_content_size(counts),
        WindowOrientation::Horizontal => horizontal_content_size(counts),
    }
}

/// Effective native minimum for the orientation: base minimum capped by the
/// monitor when known, so the cap can never be defeated by the minimum (R9).
pub fn minimum_size(constraints: SizeConstraints) -> (f32, f32) {
    let (min_width, min_height) = base_minimum(constraints.orientation);
    match constraints.screen {
        Some((screen_width, screen_height)) => {
            (min_width.min(screen_width), min_height.min(screen_height))
        }
        None => (min_width, min_height),
    }
}

/// Floor at the orientation minimum, then cap by the monitor LAST (the cap
/// wins over the floor, spec R9). `None` applies no cap and never retries.
pub fn constrain_size(size: (f32, f32), constraints: SizeConstraints) -> (f32, f32) {
    let (min_width, min_height) = base_minimum(constraints.orientation);
    let floored = (size.0.max(min_width), size.1.max(min_height));
    clamp_to_screen(floored, constraints.screen)
}

/// Launch inner size: the restored size when valid, otherwise the vertical
/// content fallback; floored at the vertical minimum, uncapped (`screen`
/// is not known before the window exists; the first frame clamps, spec R8).
pub fn launch_size(input: LaunchInput) -> (f32, f32) {
    let chosen = input
        .restored_inner_size
        .unwrap_or_else(|| vertical_content_size(input.counts));
    constrain_size(
        chosen,
        SizeConstraints {
            orientation: WindowOrientation::Vertical,
            screen: None,
        },
    )
}

fn larger_count(counts: TimerCounts) -> usize {
    counts.active.max(counts.stopped)
}

/// Orientation base minimum (spec R13): the general floors combined with the
/// mode card guard. The literal card guard adds no chrome.
fn base_minimum(orientation: WindowOrientation) -> (f32, f32) {
    match orientation {
        WindowOrientation::Vertical => (
            style::MIN_WINDOW_WIDTH.max(style::VERTICAL_MIN_WINDOW_WIDTH),
            style::MIN_WINDOW_HEIGHT,
        ),
        WindowOrientation::Horizontal => (
            style::MIN_WINDOW_WIDTH,
            style::MIN_WINDOW_HEIGHT.max(style::HORIZONTAL_MIN_WINDOW_HEIGHT),
        ),
    }
}

/// Height of `count` stacked cards, or the empty-state allowance for zero.
fn stack_height(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_HEIGHT
    } else {
        count as f32 * style::CARD_HEIGHT_ESTIMATE + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// Width of `count` cards in one horizontal row, or the empty-state
/// allowance for zero.
fn row_width(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_WIDTH
    } else {
        count as f32 * style::CARD_WIDTH_TARGET + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// The screen cap is last and wins even on a screen smaller than the floor.
fn clamp_to_screen(size: (f32, f32), screen: Option<(f32, f32)>) -> (f32, f32) {
    match screen {
        Some((screen_width, screen_height)) => {
            (size.0.min(screen_width), size.1.min(screen_height))
        }
        None => size,
    }
}

#[cfg(test)]
#[path = "window_sizing_tests.rs"]
mod tests;
