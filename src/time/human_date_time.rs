//! Human-readable UTC display format for timer timestamps: `YYYY-MM-DD HH:MM UTC`.
//! Seconds are truncated, never rounded. Pure, deterministic, std-only and
//! infallible: one allocation, no clock, no timezone database and no localization.
//! UTC is rendered explicitly (literal `UTC` suffix) so the value cannot be
//! mistaken for captured-local-time output (spec R7). Reuses the shared
//! decomposition in `iso_fields`; no duplicate calendar math lives here (spec R6).

use crate::domain::UnixSeconds;
use crate::time::iso_fields::utc_fields_from_unix_seconds;

/// Formats a timestamp as `YYYY-MM-DD HH:MM UTC`, e.g. `2026-12-14 17:05 UTC`.
pub fn format_human_utc(timestamp: UnixSeconds) -> String {
    let fields = utc_fields_from_unix_seconds(timestamp.value());
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02} UTC",
        fields.year, fields.month, fields.day, fields.hour, fields.minute
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::parse_iso_utc;

    #[test]
    fn epoch_renders_zero_padded_utc() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(0)),
            "1970-01-01 00:00 UTC"
        );
    }

    #[test]
    fn last_second_of_day_truncates_to_minute() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(86_399)),
            "1970-01-01 23:59 UTC"
        );
    }

    #[test]
    fn pre_epoch_uses_euclidean_decomposition() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(-1)),
            "1969-12-31 23:59 UTC"
        );
    }

    #[test]
    fn leap_day_2000_renders_midnight() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(951_782_400)),
            "2000-02-29 00:00 UTC"
        );
    }

    #[test]
    fn modern_date_renders_midnight() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(1_767_225_600)),
            "2026-01-01 00:00 UTC"
        );
    }

    #[test]
    fn iso_input_with_single_digit_fields_truncates_seconds() {
        let timestamp = parse_iso_utc("2026-07-09T08:07:06Z").unwrap();
        assert_eq!(format_human_utc(timestamp), "2026-07-09 08:07 UTC");
    }

    #[test]
    fn operator_example_never_rounds_seconds() {
        let timestamp = parse_iso_utc("2026-12-14T17:05:59Z").unwrap();
        assert_eq!(format_human_utc(timestamp), "2026-12-14 17:05 UTC");
    }
}
