use crate::time::SegmentVisibility;

const SECONDS_PER_HOUR_UNSIGNED: u64 = 3_600;
const SECONDS_PER_MINUTE_UNSIGNED: u64 = 60;

struct HhMmSsParts {
    hours: u64,
    minutes: u64,
    seconds: u64,
}

impl HhMmSsParts {
    fn from_total_seconds(total_seconds: u64) -> HhMmSsParts {
        let hours = total_seconds / SECONDS_PER_HOUR_UNSIGNED;
        let minutes = (total_seconds % SECONDS_PER_HOUR_UNSIGNED) / SECONDS_PER_MINUTE_UNSIGNED;
        let seconds = total_seconds % SECONDS_PER_MINUTE_UNSIGNED;
        HhMmSsParts {
            hours,
            minutes,
            seconds,
        }
    }

    fn visible_segment_texts(&self, visibility: SegmentVisibility) -> Vec<String> {
        let mut segments = Vec::new();
        if visibility.shows_hours() {
            segments.push(format!("{:02}", self.hours));
        }
        segments.push(format!("{:02}", self.minutes));
        if visibility.shows_seconds() {
            segments.push(format!("{:02}", self.seconds));
        }
        segments
    }

    fn render(&self, visibility: SegmentVisibility) -> String {
        self.visible_segment_texts(visibility).join(":")
    }
}

/// Renders a duration in seconds as `HH:MM:SS`, `MM:SS`, or `HH:MM` according to
/// `visibility`. Minutes are always shown, hours are never capped, and a negative
/// value renders its magnitude with a leading `-`.
pub fn format_hhmmss(total_seconds: i64, visibility: SegmentVisibility) -> String {
    let body = HhMmSsParts::from_total_seconds(total_seconds.unsigned_abs()).render(visibility);
    if total_seconds < 0 {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_visible_renders_full_hhmmss() {
        assert_eq!(
            format_hhmmss(3_723, SegmentVisibility::all_visible()),
            "01:02:03"
        );
    }

    #[test]
    fn hours_hidden_renders_mmss() {
        assert_eq!(
            format_hhmmss(3_723, SegmentVisibility::new(false, true).unwrap()),
            "02:03"
        );
    }

    #[test]
    fn seconds_hidden_renders_hhmm() {
        assert_eq!(
            format_hhmmss(3_723, SegmentVisibility::new(true, false).unwrap()),
            "01:02"
        );
    }

    #[test]
    fn zero_renders_all_zero_segments() {
        assert_eq!(
            format_hhmmss(0, SegmentVisibility::all_visible()),
            "00:00:00"
        );
    }

    #[test]
    fn hours_above_99_keep_all_digits() {
        assert_eq!(
            format_hhmmss(360_000, SegmentVisibility::all_visible()),
            "100:00:00"
        );
    }

    #[test]
    fn minutes_only_visible_with_hours_hidden_pads_minutes() {
        assert_eq!(
            format_hhmmss(59, SegmentVisibility::new(false, true).unwrap()),
            "00:59"
        );
    }

    #[test]
    fn negative_total_gets_minus_prefix() {
        assert_eq!(
            format_hhmmss(-61, SegmentVisibility::all_visible()),
            "-00:01:01"
        );
    }

    #[test]
    fn negative_total_with_hours_hidden() {
        assert_eq!(
            format_hhmmss(-61, SegmentVisibility::new(false, true).unwrap()),
            "-01:01"
        );
    }
}
