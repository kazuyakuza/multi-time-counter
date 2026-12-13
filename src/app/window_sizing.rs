//! egui-free window-size estimation for the launch fit-to-content rule
//! (D-F / R5.2): the initial size is content-derived — it fits the larger of
//! the Running and History lists, floors at the minimum window, and caps by
//! the monitor when it is known (the cap is last and wins over the floor).
//! The app applies this as a one-shot clamp on the first frame
//! (`tempus_deck_app::fit_window_to_content`), so later frames never fight
//! user resizes. Constants live in `style.rs`; this module owns only the
//! formula. Width never depends on the timer counts. The Wave 5
//! vertical/horizontal switch will reuse `content_size` after changing the
//! layout.

use super::style;

/// Estimated window inner size fitting the timer list content.
/// `timer_count` and `stopped_count` drive the LARGER-list estimate;
/// `screen` caps the floored result when the monitor size is known. The height
/// estimate includes the creation input row (input row + gap) above the card list.
pub fn content_size(
    timer_count: usize,
    stopped_count: usize,
    screen: Option<(f32, f32)>,
) -> (f32, f32) {
    let count = timer_count.max(stopped_count);
    let width = style::CARD_WIDTH_TARGET + style::WINDOW_HORIZONTAL_CHROME;
    let height = style::WINDOW_FIXED_HEIGHT
        + style::INITIAL_TIME_INPUT_HEIGHT_ESTIMATE
        + style::INITIAL_TIME_ACTION_SPACING
        + list_height(count);
    let floored = (
        width.max(style::MIN_WINDOW_WIDTH),
        height.max(style::MIN_WINDOW_HEIGHT),
    );
    clamp_to_screen(floored, screen)
}

/// Height of `count` stacked cards, or the empty-state allowance for zero.
fn list_height(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_HEIGHT
    } else {
        count as f32 * style::CARD_HEIGHT_ESTIMATE + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// The screen cap is last and wins even on a screen smaller than the floor
/// ("never larger than the screen"); `None` applies no cap.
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
