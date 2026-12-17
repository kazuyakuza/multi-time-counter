//! Strict scalar codecs and the six logical keys shared by both persistence
//! backends. Enumerated text is never case-folded or trimmed.

use crate::domain::HourlyRate;
use crate::settings::{AppSettings, HourlyRateDefaults};
use crate::time::SegmentVisibility;

pub(crate) const TIME_SEGMENT_VISIBILITY_KEY: &str = "time.segment_visibility";
pub(crate) const LAYOUT_ORIENTATION_KEY: &str = "layout.orientation";
pub(crate) const EXIT_BEHAVIOR_KEY: &str = "exit.behavior";
pub(crate) const HOURLY_RATE_MODE_KEY: &str = "hourly_rate.mode";
pub(crate) const HOURLY_RATE_DEFAULT_SYMBOL_KEY: &str = "hourly_rate.default_symbol";
pub(crate) const HOURLY_RATE_DEFAULT_RATE_KEY: &str = "hourly_rate.default_rate";

const SEGMENT_SEPARATOR: &str = ":";
const SYMBOL_VALIDATION_AMOUNT: f64 = 0.0;

/// Encodes to the canonical `hh:mm:ss`, `mm:ss` or `hh:mm` representation.
pub(crate) fn encode_segment_visibility(visibility: SegmentVisibility) -> String {
    let mut segments = Vec::new();
    if visibility.shows_hours() {
        segments.push("hh");
    }
    segments.push("mm");
    if visibility.shows_seconds() {
        segments.push("ss");
    }
    segments.join(SEGMENT_SEPARATOR)
}

/// Decodes through the domain type so both-hidden/MM-only text cannot decode.
pub(crate) fn decode_segment_visibility(text: &str) -> Option<SegmentVisibility> {
    match text {
        "hh:mm:ss" => SegmentVisibility::new(true, true).ok(),
        "mm:ss" => SegmentVisibility::new(false, true).ok(),
        "hh:mm" => SegmentVisibility::new(true, false).ok(),
        _ => None,
    }
}

pub(crate) fn encode_rate_mode(enabled: bool) -> String {
    if enabled {
        "true".to_string()
    } else {
        "false".to_string()
    }
}

pub(crate) fn decode_rate_mode(text: &str) -> Option<bool> {
    match text {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub(crate) fn encode_rate_amount(rate: HourlyRate) -> String {
    rate.amount().to_string()
}

pub(crate) fn decode_rate_amount(text: &str) -> Option<HourlyRate> {
    text.parse::<f64>()
        .ok()
        .and_then(|amount| HourlyRate::new(amount).ok())
}

pub(crate) fn encode_symbol(defaults: &HourlyRateDefaults) -> String {
    defaults.symbol().to_string()
}

pub(crate) fn decode_symbol(text: &str) -> Option<String> {
    HourlyRateDefaults::new(text, SYMBOL_VALIDATION_AMOUNT)
        .ok()
        .map(|defaults| defaults.symbol().to_string())
}

/// The complete resolved snapshot in the pinned canonical D1 key order.
pub(crate) fn encode_snapshot(settings: &AppSettings) -> [(String, String); 6] {
    let defaults = settings.hourly_rate_defaults();
    [
        (
            TIME_SEGMENT_VISIBILITY_KEY.to_string(),
            encode_segment_visibility(settings.segment_visibility()),
        ),
        (
            LAYOUT_ORIENTATION_KEY.to_string(),
            settings.layout_orientation().as_str().to_string(),
        ),
        (
            EXIT_BEHAVIOR_KEY.to_string(),
            settings.exit_behavior().as_str().to_string(),
        ),
        (
            HOURLY_RATE_MODE_KEY.to_string(),
            encode_rate_mode(settings.hourly_rate_mode_enabled()),
        ),
        (
            HOURLY_RATE_DEFAULT_SYMBOL_KEY.to_string(),
            encode_symbol(defaults),
        ),
        (
            HOURLY_RATE_DEFAULT_RATE_KEY.to_string(),
            encode_rate_amount(defaults.rate()),
        ),
    ]
}

#[cfg(test)]
#[path = "settings_codec_tests.rs"]
mod tests;
