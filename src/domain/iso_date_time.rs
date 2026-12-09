use crate::domain::unix_seconds::UnixSeconds;

const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_DAY: i64 = 86_400;
const DAYS_BEFORE_MARCH: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
const DAYS_PER_4_YEARS: i64 = 1_460;
const DAYS_PER_100_YEARS: i64 = 36_524;
const DAYS_PER_YEAR: i64 = 365;
const YEARS_PER_ERA: i64 = 400;
const YEARS_PER_LEAP_CYCLE: i64 = 4;
const YEARS_PER_CENTURY: i64 = 100;
const DAYS_PER_FIVE_MONTHS: i64 = 153;
const MONTH_INDEX_SCALE: i64 = 5;
const MONTH_INDEX_OFFSET: i64 = 2;
const MONTH_INDEX_LIMIT: i64 = 10;
const MONTHS_BEFORE_MARCH: i64 = 3;
const MONTHS_AFTER_FEBRUARY: i64 = 9;
const WINTER_MONTH_LIMIT: i64 = 2;
const FIRST_DAY_OF_MONTH: i64 = 1;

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

/// Howard Hinnant's public-domain `civil_from_days` algorithm, rewritten with named constants.
fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let shifted_days = days_since_epoch + DAYS_BEFORE_MARCH;
    let era = if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - (DAYS_PER_ERA - 1)
    } / DAYS_PER_ERA;
    let day_of_era = shifted_days - era * DAYS_PER_ERA;
    let year_in_era = (day_of_era - day_of_era / DAYS_PER_4_YEARS
        + day_of_era / DAYS_PER_100_YEARS
        - day_of_era / (DAYS_PER_ERA - 1))
        / DAYS_PER_YEAR;
    let year_of_era = year_in_era + era * YEARS_PER_ERA;
    let day_of_year = day_of_era
        - (DAYS_PER_YEAR * year_in_era + year_in_era / YEARS_PER_LEAP_CYCLE
            - year_in_era / YEARS_PER_CENTURY);
    let month_index = (MONTH_INDEX_SCALE * day_of_year + MONTH_INDEX_OFFSET) / DAYS_PER_FIVE_MONTHS;
    let day = day_of_year
        - (DAYS_PER_FIVE_MONTHS * month_index + MONTH_INDEX_OFFSET) / MONTH_INDEX_SCALE
        + FIRST_DAY_OF_MONTH;
    let month = if month_index < MONTH_INDEX_LIMIT {
        month_index + MONTHS_BEFORE_MARCH
    } else {
        month_index - MONTHS_AFTER_FEBRUARY
    };
    let year = if month <= WINTER_MONTH_LIMIT {
        year_of_era + 1
    } else {
        year_of_era
    };
    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
