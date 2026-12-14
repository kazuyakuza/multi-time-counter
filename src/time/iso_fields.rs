use crate::time::civil_date::{
    civil_date_from_days, days_from_civil, days_in_month, CivilDateParts,
    FIRST_DAY_OF_MONTH_UNSIGNED, FIRST_MONTH, LAST_MONTH,
};
use crate::time::{SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};

const ISO_UTC_LENGTH: usize = 20;
const YEAR_START: usize = 0;
const YEAR_LENGTH: usize = 4;
const MONTH_START: usize = 5;
const DAY_START: usize = 8;
const HOUR_START: usize = 11;
const MINUTE_START: usize = 14;
const SECOND_START: usize = 17;
const FIELD_LENGTH: usize = 2;
const YEAR_MONTH_SEPARATOR_INDEX: usize = 4;
const MONTH_DAY_SEPARATOR_INDEX: usize = 7;
const DATE_TIME_SEPARATOR_INDEX: usize = 10;
const HOUR_MINUTE_SEPARATOR_INDEX: usize = 13;
const MINUTE_SECOND_SEPARATOR_INDEX: usize = 16;
const UTC_DESIGNATOR_INDEX: usize = 19;
const FIRST_CLOCK_VALUE: i64 = 0;
const LAST_HOUR: i64 = 23;
const LAST_MINUTE_OR_SECOND: i64 = 59;
const DECIMAL_RADIX: i64 = 10;
const ASCII_ZERO: u8 = b'0';

pub(super) struct IsoFields {
    pub(super) year: i64,
    pub(super) month: u32,
    pub(super) day: u32,
    pub(super) hour: i64,
    pub(super) minute: i64,
    pub(super) second: i64,
}

pub(super) fn read_iso_fields(bytes: &[u8]) -> Option<IsoFields> {
    if !has_valid_layout(bytes) {
        return None;
    }
    let year = read_digits(bytes, YEAR_START, YEAR_LENGTH)?;
    let month = read_digits(bytes, MONTH_START, FIELD_LENGTH)? as u32;
    let day = read_digits(bytes, DAY_START, FIELD_LENGTH)? as u32;
    let hour = read_digits(bytes, HOUR_START, FIELD_LENGTH)?;
    let minute = read_digits(bytes, MINUTE_START, FIELD_LENGTH)?;
    let second = read_digits(bytes, SECOND_START, FIELD_LENGTH)?;
    Some(IsoFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
    })
}

pub(super) fn fields_are_valid(fields: &IsoFields) -> bool {
    is_valid_month(fields.month)
        && is_valid_day(fields.year, fields.month, fields.day)
        && is_valid_hour(fields.hour)
        && is_valid_minute_or_second(fields.minute)
        && is_valid_minute_or_second(fields.second)
}

pub(super) fn unix_seconds_from_fields(fields: &IsoFields) -> i64 {
    let days = days_from_civil(CivilDateParts {
        year: fields.year,
        month: fields.month,
        day: fields.day,
    });
    days * SECONDS_PER_DAY
        + fields.hour * SECONDS_PER_HOUR
        + fields.minute * SECONDS_PER_MINUTE
        + fields.second
}

pub(super) fn utc_fields_from_unix_seconds(seconds_since_epoch: i64) -> IsoFields {
    let days = seconds_since_epoch.div_euclid(SECONDS_PER_DAY);
    let seconds_of_day = seconds_since_epoch.rem_euclid(SECONDS_PER_DAY);
    let hour = seconds_of_day / SECONDS_PER_HOUR;
    let minute = (seconds_of_day % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE;
    let second = seconds_of_day % SECONDS_PER_MINUTE;
    let (year, month, day) = civil_date_from_days(days);
    IsoFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}

fn has_valid_layout(bytes: &[u8]) -> bool {
    bytes.len() == ISO_UTC_LENGTH && separators_match(bytes)
}

fn separators_match(bytes: &[u8]) -> bool {
    byte_at_is(bytes, YEAR_MONTH_SEPARATOR_INDEX, b'-')
        && byte_at_is(bytes, MONTH_DAY_SEPARATOR_INDEX, b'-')
        && byte_at_is(bytes, DATE_TIME_SEPARATOR_INDEX, b'T')
        && byte_at_is(bytes, HOUR_MINUTE_SEPARATOR_INDEX, b':')
        && byte_at_is(bytes, MINUTE_SECOND_SEPARATOR_INDEX, b':')
        && byte_at_is(bytes, UTC_DESIGNATOR_INDEX, b'Z')
}

fn byte_at_is(bytes: &[u8], index: usize, expected: u8) -> bool {
    bytes.get(index) == Some(&expected)
}

fn read_digits(bytes: &[u8], start: usize, length: usize) -> Option<i64> {
    let slice = bytes.get(start..start + length)?;
    slice.iter().try_fold(0_i64, |value, byte| {
        Some(value * DECIMAL_RADIX + digit_value(*byte)?)
    })
}

fn digit_value(byte: u8) -> Option<i64> {
    if !byte.is_ascii_digit() {
        return None;
    }
    Some(i64::from(byte - ASCII_ZERO))
}

fn is_valid_month(month: u32) -> bool {
    (FIRST_MONTH..=LAST_MONTH).contains(&month)
}

fn is_valid_day(year: i64, month: u32, day: u32) -> bool {
    (FIRST_DAY_OF_MONTH_UNSIGNED..=days_in_month(year, month)).contains(&day)
}

fn is_valid_hour(hour: i64) -> bool {
    (FIRST_CLOCK_VALUE..=LAST_HOUR).contains(&hour)
}

fn is_valid_minute_or_second(value: i64) -> bool {
    (FIRST_CLOCK_VALUE..=LAST_MINUTE_OR_SECOND).contains(&value)
}
