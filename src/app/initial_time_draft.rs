//! Transient creation draft for the Running tab's initial-time (backdating)
//! input: three u32 segments plus pure text helpers. UI-session state only —
//! never persisted, never stored in `AppState`. Egui-free by design.

use crate::domain::OffsetSegments;

pub struct InitialTimeDraft {
    segments: OffsetSegments, // private per spec R1
}

impl Default for InitialTimeDraft {
    fn default() -> Self {
        Self {
            segments: OffsetSegments {
                hours: 0,
                minutes: 0,
                seconds: 0,
            },
        }
    }
}

impl InitialTimeDraft {
    /// Copy for the queued action payload; later edits cannot alter it.
    pub fn segments(&self) -> OffsetSegments {
        self.segments
    }

    /// Mutable access for the input renderer only.
    pub fn segments_mut(&mut self) -> &mut OffsetSegments {
        &mut self.segments
    }

    /// Every subsequent new-timer draft starts at 00:00:00 (same value as `Default`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Accepts an optionally whitespace-padded base-10 `u32`; empty, negative,
/// fractional, nonnumeric, or overflowing text yields `None`.
pub fn parse_segment(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok()
}

/// At least two digits with leading zeroes; hours above 99 keep every digit.
pub fn format_segment(value: u32) -> String {
    format!("{value:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_segments() -> OffsetSegments {
        OffsetSegments {
            hours: 0,
            minutes: 0,
            seconds: 0,
        }
    }

    #[test]
    fn default_draft_is_all_zero() {
        assert_eq!(InitialTimeDraft::default().segments(), zero_segments());
    }

    #[test]
    fn segments_returns_a_copy() {
        let mut draft = InitialTimeDraft::default();
        let mut copied_segments = draft.segments();
        copied_segments.hours = 9;
        assert_eq!(draft.segments(), zero_segments());
    }

    #[test]
    fn reset_clears_nonzero_segments() {
        let mut draft = InitialTimeDraft::default();
        let segments = draft.segments_mut();
        segments.hours = 1;
        segments.minutes = 2;
        segments.seconds = 3;
        draft.reset();
        assert_eq!(draft.segments(), zero_segments());
    }

    #[test]
    fn parse_segment_accepts_plain_and_whitespace_padded_digits() {
        assert_eq!(parse_segment("0"), Some(0));
        assert_eq!(parse_segment(" 7 "), Some(7));
        assert_eq!(parse_segment("0009"), Some(9));
    }

    #[test]
    fn parse_segment_rejects_empty_text() {
        assert_eq!(parse_segment(""), None);
        assert_eq!(parse_segment("   "), None);
    }

    #[test]
    fn parse_segment_rejects_negative_text() {
        assert_eq!(parse_segment("-1"), None);
    }

    #[test]
    fn parse_segment_rejects_fractional_text() {
        assert_eq!(parse_segment("1.5"), None);
    }

    #[test]
    fn parse_segment_rejects_nonnumeric_text() {
        assert_eq!(parse_segment("abc"), None);
    }

    #[test]
    fn parse_segment_rejects_overflowing_text() {
        assert_eq!(parse_segment("4294967296"), None);
    }

    #[test]
    fn parse_segment_accepts_the_u32_maximum() {
        assert_eq!(parse_segment("4294967295"), Some(4_294_967_295));
    }

    #[test]
    fn format_segment_pads_to_two_digits() {
        assert_eq!(format_segment(0), "00");
        assert_eq!(format_segment(7), "07");
        assert_eq!(format_segment(59), "59");
    }

    #[test]
    fn format_segment_keeps_digits_above_99() {
        assert_eq!(format_segment(100), "100");
        assert_eq!(format_segment(12_345), "12345");
    }
}
