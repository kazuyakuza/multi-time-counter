use crate::domain::UnixSeconds;
use crate::time::civil_date::civil_date_from_days;
use crate::time::iso_fields::{fields_are_valid, read_iso_fields, unix_seconds_from_fields};
use crate::time::{TimeError, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};

/// Formats a timestamp as UTC `YYYY-MM-DDTHH:MM:SSZ`.
/// The domain does not read the OS timezone; UTC is deterministic.
pub fn format_iso_utc(timestamp: UnixSeconds) -> String {
    let seconds = timestamp.value();
    let days = seconds.div_euclid(SECONDS_PER_DAY);
    let seconds_of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    let hour = seconds_of_day / SECONDS_PER_HOUR;
    let minute = (seconds_of_day % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE;
    let second = seconds_of_day % SECONDS_PER_MINUTE;
    let (year, month, day) = civil_date_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, minute, second
    )
}

/// Parses the strict 20-byte `YYYY-MM-DDTHH:MM:SSZ` form. Any deviation —
/// including a leap second, i.e. a seconds field of `60` — is rejected with
/// `TimeError::MalformedIsoTimestamp`.
pub fn parse_iso_utc(text: &str) -> Result<UnixSeconds, TimeError> {
    read_iso_fields(text.as_bytes())
        .filter(fields_are_valid)
        .map(|fields| UnixSeconds::new(unix_seconds_from_fields(&fields)))
        .ok_or_else(|| malformed_timestamp(text))
}

fn malformed_timestamp(text: &str) -> TimeError {
    TimeError::MalformedIsoTimestamp {
        input: text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_malformed(input: &str) {
        let expected = TimeError::MalformedIsoTimestamp {
            input: input.to_string(),
        };
        assert_eq!(parse_iso_utc(input), Err(expected));
    }

    #[test]
    fn epoch_formats_to_midnight() {
        assert_eq!(format_iso_utc(UnixSeconds::new(0)), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn last_second_of_epoch_day_formats_correctly() {
        assert_eq!(
            format_iso_utc(UnixSeconds::new(86_399)),
            "1970-01-01T23:59:59Z"
        );
    }

    #[test]
    fn leap_day_formats_correctly() {
        assert_eq!(
            format_iso_utc(UnixSeconds::new(951_782_400)),
            "2000-02-29T00:00:00Z"
        );
    }

    #[test]
    fn modern_date_formats_correctly() {
        assert_eq!(
            format_iso_utc(UnixSeconds::new(1_767_225_600)),
            "2026-01-01T00:00:00Z"
        );
    }

    #[test]
    fn parse_epoch_returns_zero() {
        assert_eq!(
            parse_iso_utc("1970-01-01T00:00:00Z"),
            Ok(UnixSeconds::new(0))
        );
    }

    #[test]
    fn parse_leap_day_2000() {
        assert_eq!(
            parse_iso_utc("2000-02-29T00:00:00Z"),
            Ok(UnixSeconds::new(951_782_400))
        );
    }

    #[test]
    fn parse_modern_date() {
        assert_eq!(
            parse_iso_utc("2026-01-01T00:00:00Z"),
            Ok(UnixSeconds::new(1_767_225_600))
        );
    }

    #[test]
    fn round_trip_with_format_iso_utc() {
        for value in [0, 86_399, 951_782_400, 1_767_225_600, 1_781_000_000] {
            let timestamp = UnixSeconds::new(value);
            assert_eq!(parse_iso_utc(&format_iso_utc(timestamp)), Ok(timestamp));
        }
    }

    #[test]
    fn accepts_feb_29_in_leap_year() {
        assert!(parse_iso_utc("2024-02-29T00:00:00Z").is_ok());
    }

    #[test]
    fn rejects_wrong_length() {
        assert_malformed("1970-01-01T00:00:00");
    }

    #[test]
    fn rejects_lowercase_z() {
        assert_malformed("1970-01-01T00:00:00z");
    }

    #[test]
    fn rejects_space_instead_of_t() {
        assert_malformed("1970-01-01 00:00:00Z");
    }

    #[test]
    fn rejects_non_digit() {
        assert_malformed("19a0-01-01T00:00:00Z");
    }

    #[test]
    fn rejects_plus_sign_in_year() {
        assert_malformed("+970-01-01T00:00:00Z");
    }

    #[test]
    fn rejects_month_13() {
        assert_malformed("2026-13-01T00:00:00Z");
    }

    #[test]
    fn rejects_month_zero() {
        assert_malformed("2026-00-01T00:00:00Z");
    }

    #[test]
    fn rejects_feb_30() {
        assert_malformed("2026-02-30T00:00:00Z");
    }

    #[test]
    fn rejects_feb_29_in_common_year() {
        assert_malformed("2026-02-29T00:00:00Z");
    }

    #[test]
    fn rejects_hour_24() {
        assert_malformed("2026-01-01T24:00:00Z");
    }

    #[test]
    fn rejects_minute_60() {
        assert_malformed("2026-01-01T00:60:00Z");
    }

    #[test]
    fn rejects_leap_second() {
        assert_malformed("2026-06-30T23:59:60Z");
    }

    #[test]
    fn rejects_empty_string() {
        assert_malformed("");
    }

    #[test]
    fn rejects_multibyte_input_without_panicking() {
        assert_malformed(&"é".repeat(10));
    }
}
