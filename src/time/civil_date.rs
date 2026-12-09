pub(super) const DAYS_BEFORE_MARCH: i64 = 719_468;
pub(super) const DAYS_PER_ERA: i64 = 146_097;
pub(super) const DAYS_PER_4_YEARS: i64 = 1_460;
pub(super) const DAYS_PER_100_YEARS: i64 = 36_524;
pub(super) const DAYS_PER_YEAR: i64 = 365;
pub(super) const YEARS_PER_ERA: i64 = 400;
pub(super) const YEARS_PER_LEAP_CYCLE: i64 = 4;
pub(super) const YEARS_PER_CENTURY: i64 = 100;
pub(super) const DAYS_PER_FIVE_MONTHS: i64 = 153;
pub(super) const MONTH_INDEX_SCALE: i64 = 5;
pub(super) const MONTH_INDEX_OFFSET: i64 = 2;
pub(super) const MONTH_INDEX_LIMIT: i64 = 10;
pub(super) const MONTHS_BEFORE_MARCH: i64 = 3;
pub(super) const MONTHS_AFTER_FEBRUARY: i64 = 9;
pub(super) const WINTER_MONTH_LIMIT: u32 = 2;
pub(super) const FIRST_DAY_OF_MONTH: i64 = 1;

pub(super) const FIRST_MONTH: u32 = 1;
pub(super) const LAST_MONTH: u32 = 12;
pub(super) const FIRST_DAY_OF_MONTH_UNSIGNED: u32 = 1;
pub(super) const DAYS_IN_LONG_MONTH: u32 = 31;
pub(super) const DAYS_IN_SHORT_MONTH: u32 = 30;
pub(super) const DAYS_IN_COMMON_FEBRUARY: u32 = 28;
pub(super) const DAYS_IN_LEAP_FEBRUARY: u32 = 29;
pub(super) const LEAP_YEAR_DIVISOR: i64 = 4;
pub(super) const LEAP_CENTURY_DIVISOR: i64 = 100;
pub(super) const LEAP_ERA_DIVISOR: i64 = 400;
pub(super) const ZERO_FILLED_DIVISOR_REMAINDER: i64 = 0;

/// Howard Hinnant's public-domain `civil_from_days` algorithm, rewritten with named constants.
pub(super) fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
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
    let year = if month <= i64::from(WINTER_MONTH_LIMIT) {
        year_of_era + 1
    } else {
        year_of_era
    };
    (year, month as u32, day as u32)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CivilDateParts {
    pub(super) year: i64,
    pub(super) month: u32,
    pub(super) day: u32,
}

/// Howard Hinnant's public-domain `days_from_civil` algorithm — the inverse of
/// `civil_date_from_days` — rewritten with named constants.
pub(super) fn days_from_civil(parts: CivilDateParts) -> i64 {
    let shifted_year = if parts.month <= WINTER_MONTH_LIMIT {
        parts.year - 1
    } else {
        parts.year
    };
    let era = shifted_year.div_euclid(LEAP_ERA_DIVISOR);
    let year_of_era = shifted_year.rem_euclid(LEAP_ERA_DIVISOR);
    let month_as_i64 = i64::from(parts.month);
    let shifted_month = if month_as_i64 > i64::from(WINTER_MONTH_LIMIT) {
        month_as_i64 - MONTHS_BEFORE_MARCH
    } else {
        month_as_i64 + MONTHS_AFTER_FEBRUARY
    };
    let day = i64::from(parts.day);
    let day_of_year =
        (DAYS_PER_FIVE_MONTHS * shifted_month + MONTH_INDEX_OFFSET) / MONTH_INDEX_SCALE + day
            - FIRST_DAY_OF_MONTH;
    let day_of_era = year_of_era * DAYS_PER_YEAR + year_of_era / YEARS_PER_LEAP_CYCLE
        - year_of_era / YEARS_PER_CENTURY
        + day_of_year;
    era * DAYS_PER_ERA + day_of_era - DAYS_BEFORE_MARCH
}

fn is_divisible(value: i64, divisor: i64) -> bool {
    value % divisor == ZERO_FILLED_DIVISOR_REMAINDER
}

fn is_leap_year(year: i64) -> bool {
    let is_multiple_of_400 = is_divisible(year, LEAP_ERA_DIVISOR);
    let is_multiple_of_100 = is_divisible(year, LEAP_CENTURY_DIVISOR);
    let is_multiple_of_4 = is_divisible(year, LEAP_YEAR_DIVISOR);
    is_multiple_of_400 || (is_multiple_of_4 && !is_multiple_of_100)
}

pub(super) fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        2 => {
            if is_leap_year(year) {
                DAYS_IN_LEAP_FEBRUARY
            } else {
                DAYS_IN_COMMON_FEBRUARY
            }
        }
        4 | 6 | 9 | 11 => DAYS_IN_SHORT_MONTH,
        _ => DAYS_IN_LONG_MONTH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_from_civil_epoch_is_zero() {
        let parts = CivilDateParts {
            year: 1970,
            month: FIRST_MONTH,
            day: FIRST_DAY_OF_MONTH_UNSIGNED,
        };
        assert_eq!(days_from_civil(parts), 0);
    }

    #[test]
    fn days_from_civil_leap_day_2000() {
        let parts = CivilDateParts {
            year: 2000,
            month: 2,
            day: 29,
        };
        assert_eq!(days_from_civil(parts), 11_016);
    }

    #[test]
    fn days_from_civil_round_trips_with_civil_date_from_days() {
        for day in [0, 1, 11_016, 20_454] {
            let (year, month, day_of_month) = civil_date_from_days(day);
            let parts = CivilDateParts {
                year,
                month,
                day: day_of_month,
            };
            assert_eq!(days_from_civil(parts), day);
        }
    }

    #[test]
    fn is_leap_year_century_rules() {
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2026));
    }

    #[test]
    fn days_in_month_february_leap_and_common() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 12), 31);
    }
}
