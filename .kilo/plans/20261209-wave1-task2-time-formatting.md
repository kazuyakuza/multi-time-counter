# Plan — Wave 1 Task 2: Time Formatting Helpers

> Source TODO: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` → "Task 2" (top Context block applies).
> Global plan: `.kilo/plans/20261209-wave1-domain-model-persistence.md` (Task 2 cycle 4.1–4.6).
> Audience: JUNIOR implementer under 50% restriction. Follow the steps in order. Do not change scope, names, signatures or file layout. Do not edit the TODO file, plan files, `.agent/` or `docs/` files.

## 0. Decisions

| # | Topic | Decision |
|---|-------|----------|
| D1 | Layout | New module folder `src/time/`, declared as `pub mod time;` in `src/lib.rs`. `src/domain/iso_date_time.rs` is moved to `src/time/iso_date_time.rs`. |
| D2 | Errors | New `time::TimeError` enum in `src/time/time_error.rs`. `DomainError` is NOT changed. |
| D3 | Visibility | `SegmentVisibility` struct with private `bool` fields. Validated constructor `new(show_hours: bool, show_seconds: bool) -> Result<SegmentVisibility, TimeError>` rejects `(false, false)`. |
| D4 | Both-hidden rendering | Not implemented. The type forbids both segments hidden, so the "MM"-only rendering is unreachable. Only three renderings exist: `HH:MM:SS`, `MM:SS`, `HH:MM`. MM is always shown. |
| D5 | Formatter | `format_hhmmss(total_seconds: i64, visibility: SegmentVisibility) -> String`. Negative input gets a `-` prefix and is rendered from `unsigned_abs()`. No clamping. Hours are not capped (100 h renders as `100:00:00`). |
| D6 | ISO parse | `parse_iso_utc(text: &str) -> Result<UnixSeconds, TimeError>` in `src/time/iso_date_time.rs`, next to `format_iso_utc`. Strict 20-byte format `YYYY-MM-DDTHH:MM:SSZ`, byte-level only. Leap seconds (`:60`) are rejected. |
| D7 | Shared constants | `src/time/time_units.rs` owns the signed constants `SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY` (type `i64`). The private copies in `iso_date_time.rs` and `src/domain/initial_offset.rs` are removed; `initial_offset.rs` imports from `crate::time`. |
| D8 | UnixSeconds | Stays in `src/domain/unix_seconds.rs`. `src/time/` imports it as `crate::domain::UnixSeconds`. The `domain` ↔ `time` mutual reference is accepted (legal within one crate). |
| D9 | Visibility default | `SegmentVisibility::all_visible()` returns both segments shown. No `Default` derive. |
| D10 | Scope | Pure helpers only. No UI, no persistence, no `main.rs` change, no new crate, no `Cargo.toml` / `Cargo.lock` change, no version bump (stays 0.1.0). |

## 1. Target file layout (after this task)

```
src/
  lib.rs                      EDIT: add `pub mod time;`
  domain/
    mod.rs                    EDIT: remove `mod iso_date_time;` and `pub use iso_date_time::format_iso_utc;`
    timer.rs                  EDIT: import format_iso_utc from crate::time
    initial_offset.rs         EDIT: remove 2 private consts, import them from crate::time
    iso_date_time.rs          MOVED (git mv) to src/time/iso_date_time.rs
  time/                       NEW folder
    mod.rs                    module declarations and re-exports
    time_units.rs             3 signed constants
    time_error.rs             TimeError enum
    segment_visibility.rs     SegmentVisibility
    hhmmss.rs                 format_hhmmss and its private helper struct
    civil_date.rs             day-count and civil-date conversions (crate-internal)
    iso_date_time.rs          format_iso_utc (moved) and parse_iso_utc
```

Line budget: every file must stay at or below 200 lines in total, and ideally at or below 125 code lines (excluding blanks, imports and tests). If a file exceeds 200 lines, stop and return to the caller. The only permitted split is described in Step 6.

## 2. Implementation order

1. Step 0 — pre-flight (read only).
2. Step 1 — create `src/time/time_units.rs`.
3. Step 2 — `git mv src/domain/iso_date_time.rs src/time/iso_date_time.rs`.
4. Step 3 — create `src/time/civil_date.rs` (moved calendar code + new day-count code).
5. Step 4 — edit `src/time/iso_date_time.rs` (strip moved code, add parser, add tests).
6. Step 5 — create `src/time/time_error.rs`.
7. Step 6 — create `src/time/segment_visibility.rs`.
8. Step 7 — create `src/time/hhmmss.rs`.
9. Step 8 — create `src/time/mod.rs`.
10. Step 9 — edit `src/lib.rs`.
11. Step 10 — edit `src/domain/mod.rs`.
12. Step 11 — edit `src/domain/timer.rs`.
13. Step 12 — edit `src/domain/initial_offset.rs`.
14. Step 13 — container gate.
15. Step 14 — commit.

### Step 0 — Pre-flight (read only)

1. `git status` (bash, one command). The tree must be clean apart from planning files. If unrelated changes exist, stop and return to the caller.
2. `git branch --show-current` (bash, one command). If the output is `main`, stop and return to the caller. Do not create, switch or merge branches.
3. Read `.gitignore`.

### Step 1 — Create `src/time/time_units.rs`

Exact content (three lines of constants, no other items, no tests):

- `pub const SECONDS_PER_MINUTE: i64 = 60;`
- `pub const SECONDS_PER_HOUR: i64 = 3_600;`
- `pub const SECONDS_PER_DAY: i64 = 86_400;`

### Step 2 — Move the ISO file

Run `git mv src/domain/iso_date_time.rs src/time/iso_date_time.rs` (bash, one command). Git history follows the file. Content edits come later in Step 4.

### Step 3 — Create `src/time/civil_date.rs`

Crate-internal module. Every item is `pub(super)` except private helpers. Imports: none from crate root except what is listed.

Named constants (all `i64` unless stated):

Moved from the old `iso_date_time.rs`, values unchanged:
- `DAYS_BEFORE_MARCH = 719_468`
- `DAYS_PER_ERA = 146_097`
- `DAYS_PER_4_YEARS = 1_460`
- `DAYS_PER_100_YEARS = 36_524`
- `DAYS_PER_YEAR = 365`
- `YEARS_PER_ERA = 400`
- `YEARS_PER_LEAP_CYCLE = 4`
- `YEARS_PER_CENTURY = 100`
- `DAYS_PER_FIVE_MONTHS = 153`
- `MONTH_INDEX_SCALE = 5`
- `MONTH_INDEX_OFFSET = 2`
- `MONTH_INDEX_LIMIT = 10`
- `MONTHS_BEFORE_MARCH = 3`
- `MONTHS_AFTER_FEBRUARY = 9`
- `WINTER_MONTH_LIMIT = 2`
- `FIRST_DAY_OF_MONTH = 1`

New constants:
- `FIRST_MONTH: u32 = 1`
- `LAST_MONTH: u32 = 12`
- `FIRST_DAY_OF_MONTH_UNSIGNED: u32 = 1` (name used by `iso_date_time.rs` range check; `u32` type)
- `DAYS_IN_LONG_MONTH: u32 = 31`
- `DAYS_IN_SHORT_MONTH: u32 = 30`
- `DAYS_IN_COMMON_FEBRUARY: u32 = 28`
- `DAYS_IN_LEAP_FEBRUARY: u32 = 29`
- `LEAP_YEAR_DIVISOR: i64 = 4`
- `LEAP_CENTURY_DIVISOR: i64 = 100`
- `LEAP_ERA_DIVISOR: i64 = 400`
- `ZERO_FILLED_DIVISOR_REMAINDER: i64 = 0` (compared against `%` results)

Items:

1. Moved function, body unchanged: `pub(super) fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32)`. Keep the existing doc comment that credits Howard Hinnant's algorithm.

2. DTO (documented exception to private fields, same pattern as `OffsetSegments` in `initial_offset.rs`):
   ```rust
   pub(super) struct CivilDateParts {
       pub(super) year: i64,
       pub(super) month: u32,
       pub(super) day: u32,
   }
   ```

3. `pub(super) fn days_from_civil(parts: CivilDateParts) -> i64`. Algorithm (Hinnant `days_from_civil`), using `i64` for every intermediate value:
   - `shifted_year = if parts.month <= 2 { parts.year - 1 } else { parts.year }`
   - `era = shifted_year.div_euclid(LEAP_ERA_DIVISOR)`
   - `year_of_era = shifted_year.rem_euclid(LEAP_ERA_DIVISOR)`
   - `shifted_month = if parts.month > 2 { parts.month - 3 } else { parts.month + 9 }` (convert `month` to `i64` first)
   - `day_of_year = (DAYS_PER_FIVE_MONTHS * shifted_month + MONTH_INDEX_OFFSET) / MONTH_INDEX_SCALE + day - FIRST_DAY_OF_MONTH`
   - `day_of_era = year_of_era * DAYS_PER_YEAR + year_of_era / YEARS_PER_LEAP_CYCLE - year_of_era / YEARS_PER_CENTURY + day_of_year`
   - result = `era * DAYS_PER_ERA + day_of_era - DAYS_BEFORE_MARCH`
   Split into two private helper functions if the body exceeds 50 lines (it should not).

4. Private `fn is_divisible(value: i64, divisor: i64) -> bool` returning `value % divisor == ZERO_FILLED_DIVISOR_REMAINDER`.

5. Private `fn is_leap_year(year: i64) -> bool`:
   - `let is_multiple_of_400 = is_divisible(year, LEAP_ERA_DIVISOR);`
   - `let is_multiple_of_100 = is_divisible(year, LEAP_CENTURY_DIVISOR);`
   - `let is_multiple_of_4 = is_divisible(year, LEAP_YEAR_DIVISOR);`
   - return `is_multiple_of_400 || (is_multiple_of_4 && !is_multiple_of_100)`
   (This is a return expression, not an `if`/`while` condition.)

6. `pub(super) fn days_in_month(year: i64, month: u32) -> u32`:
   - `match month` with arms `2` → `if is_leap_year(year) { DAYS_IN_LEAP_FEBRUARY } else { DAYS_IN_COMMON_FEBRUARY }`, `4 | 6 | 9 | 11` → `DAYS_IN_SHORT_MONTH`, `_` → `DAYS_IN_LONG_MONTH`.
   - Caller must pass a month in `FIRST_MONTH..=LAST_MONTH`.

Unit tests in `civil_date.rs` (module `tests`, `use super::*;`):
- `days_from_civil_epoch_is_zero`: `days_from_civil(CivilDateParts { year: 1970, month: 1, day: 1 }) == 0`.
- `days_from_civil_leap_day_2000`: 2000-02-29 → `11_016`.
- `days_from_civil_round_trips_with_civil_date_from_days`: for each day in `[0, 1, 11_016, 20_454]`, `civil_date_from_days(d)` gives `(y, m, dd)` and `days_from_civil` of those parts returns `d`.
- `is_leap_year_century_rules`: 1900 → false, 2000 → true, 2024 → true, 2026 → false.
- `days_in_month_february_leap_and_common`: (2024, 2) → 29; (2026, 2) → 28; (2026, 4) → 30; (2026, 12) → 31.

If a round-trip or epoch test fails, the algorithm port is wrong. Fix the algorithm, never the expected value.

### Step 4 — Edit `src/time/iso_date_time.rs`

After Step 2 the file still has the old content. Make these edits:

1. Replace the header imports with exactly:
   ```rust
   use crate::domain::UnixSeconds;
   use crate::time::civil_date::{civil_date_from_days, days_from_civil, days_in_month, CivilDateParts};
   use crate::time::{TimeError, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
   ```
   The old import `crate::domain::unix_seconds::UnixSeconds` is invalid after the move, because `unix_seconds` is private to `domain`.
2. Delete the local constants `SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY` and all calendar constants. Delete the `civil_date_from_days` function. These now live in `civil_date.rs`.
3. Keep `pub fn format_iso_utc(timestamp: UnixSeconds) -> String` with its body unchanged, and its doc comment.
4. Add the private layout constants (all `usize` unless stated):
   - `ISO_UTC_LENGTH = 20`
   - `YEAR_START = 0`, `YEAR_LENGTH = 4`
   - `MONTH_START = 5`, `DAY_START = 8`, `HOUR_START = 11`, `MINUTE_START = 14`, `SECOND_START = 17`; each two digits long (`FIELD_LENGTH = 2`)
   - `YEAR_MONTH_SEPARATOR_INDEX = 4` (`b'-'`), `MONTH_DAY_SEPARATOR_INDEX = 7` (`b'-'`), `DATE_TIME_SEPARATOR_INDEX = 10` (`b'T'`), `HOUR_MINUTE_SEPARATOR_INDEX = 13` (`b':'`), `MINUTE_SECOND_SEPARATOR_INDEX = 16` (`b':'`), `UTC_DESIGNATOR_INDEX = 19` (`b'Z'`)
   - `FIRST_CLOCK_VALUE = 0`, `LAST_HOUR = 23`, `LAST_MINUTE_OR_SECOND = 59`
   - `DECIMAL_RADIX: i64 = 10`, `ASCII_ZERO = b'0'`
5. Private struct:
   ```rust
   struct IsoFields {
       year: i64,
       month: u32,
       day: u32,
       hour: i64,
       minute: i64,
       second: i64,
   }
   ```
   No `pub` fields.
6. Functions and their bodies (each under 50 lines):
   - `pub fn parse_iso_utc(text: &str) -> Result<UnixSeconds, TimeError>`:
     `read_iso_fields(text.as_bytes()).filter(fields_are_valid).map(|fields| UnixSeconds::new(unix_seconds_from_fields(&fields))).ok_or_else(|| malformed_timestamp(text))`
   - `fn read_iso_fields(bytes: &[u8]) -> Option<IsoFields>`: first `if !has_valid_layout(bytes) { return None; }`, then build `IsoFields` from `read_digits` calls, each followed by `?`. Use the constants above. Return `Some(IsoFields { ... })`.
   - `fn has_valid_layout(bytes: &[u8]) -> bool`: `bytes.len() == ISO_UTC_LENGTH && separators_match(bytes)`.
   - `fn separators_match(bytes: &[u8]) -> bool`: returns `byte_at_is(bytes, YEAR_MONTH_SEPARATOR_INDEX, b'-') && ...` for all six separator positions.
   - `fn byte_at_is(bytes: &[u8], index: usize, expected: u8) -> bool`: `bytes.get(index) == Some(&expected)`.
   - `fn read_digits(bytes: &[u8], start: usize, length: usize) -> Option<i64>`: `let slice = bytes.get(start..start + length)?;` then fold over the slice: each byte must satisfy `is_ascii_digit()`; accumulate `value * DECIMAL_RADIX + i64::from(byte - ASCII_ZERO)`. Use `slice.iter().try_fold(0_i64, ...)` with an `if !byte.is_ascii_digit() { return None }`-style check in a helper `fn digit_value(byte: u8) -> Option<i64>` (single `if` condition). Never slice `&str`.
   - `fn fields_are_valid(fields: &IsoFields) -> bool`: `is_valid_month(fields.month) && is_valid_day(fields.year, fields.month, fields.day) && is_valid_hour(fields.hour) && is_valid_minute_or_second(fields.minute) && is_valid_minute_or_second(fields.second)`. This is a return expression.
   - `fn is_valid_month(month: u32) -> bool`: `(FIRST_MONTH..=LAST_MONTH).contains(&month)`.
   - `fn is_valid_day(year: i64, month: u32, day: u32) -> bool`: `(FIRST_DAY_OF_MONTH_UNSIGNED..=days_in_month(year, month)).contains(&day)`. Safe because `&&` in `fields_are_valid` evaluates the month check first.
   - `fn is_valid_hour(hour: i64) -> bool`: `(FIRST_CLOCK_VALUE..=LAST_HOUR).contains(&hour)`.
   - `fn is_valid_minute_or_second(value: i64) -> bool`: `(FIRST_CLOCK_VALUE..=LAST_MINUTE_OR_SECOND).contains(&value)`.
   - `fn unix_seconds_from_fields(fields: &IsoFields) -> i64`: `let days = days_from_civil(CivilDateParts { year: fields.year, month: fields.month, day: fields.day }); days * SECONDS_PER_DAY + fields.hour * SECONDS_PER_HOUR + fields.minute * SECONDS_PER_MINUTE + fields.second`.
   - `fn malformed_timestamp(text: &str) -> TimeError`: `TimeError::MalformedIsoTimestamp { input: text.to_string() }`.
   Note: `read_digits` is called for year, month, day, hour, minute and second. `FIELD_LENGTH` applies to all but year (`YEAR_LENGTH`).
7. Test module (`#[cfg(test)] mod tests`, `use super::*;`). Keep the four existing format tests unchanged (`epoch_formats_to_midnight`, `last_second_of_epoch_day_formats_correctly`, `leap_day_formats_correctly`, `modern_date_formats_correctly`). Add these parse tests:
   - `parse_epoch_returns_zero`: `"1970-01-01T00:00:00Z"` → `Ok(UnixSeconds::new(0))`.
   - `parse_leap_day_2000`: `"2000-02-29T00:00:00Z"` → `951_782_400`.
   - `parse_modern_date`: `"2026-01-01T00:00:00Z"` → `1_767_225_600`.
   - `round_trip_with_format_iso_utc`: for each of `0`, `86_399`, `951_782_400`, `1_767_225_600`, `1_781_000_000`: `parse_iso_utc(&format_iso_utc(UnixSeconds::new(t)))` equals `Ok(UnixSeconds::new(t))`.
   - `accepts_feb_29_in_leap_year`: `"2024-02-29T00:00:00Z"` → `Ok`.
   - `rejects_wrong_length`: `"1970-01-01T00:00:00"` → `Err(TimeError::MalformedIsoTimestamp { input })`.
   - `rejects_lowercase_z`: `"1970-01-01T00:00:00z"`.
   - `rejects_space_instead_of_t`: `"1970-01-01 00:00:00Z"`.
   - `rejects_non_digit`: `"19a0-01-01T00:00:00Z"`.
   - `rejects_plus_sign_in_year`: `"+970-01-01T00:00:00Z"`.
   - `rejects_month_13`: `"2026-13-01T00:00:00Z"`.
   - `rejects_month_zero`: `"2026-00-01T00:00:00Z"`.
   - `rejects_feb_30`: `"2026-02-30T00:00:00Z"`.
   - `rejects_feb_29_in_common_year`: `"2026-02-29T00:00:00Z"`.
   - `rejects_hour_24`: `"2026-01-01T24:00:00Z"`.
   - `rejects_minute_60`: `"2026-01-01T00:60:00Z"`.
   - `rejects_leap_second`: `"2026-06-30T23:59:60Z"`.
   - `rejects_empty_string`: `""`.
   - `rejects_multibyte_input_without_panicking`: `"é".repeat(10)` (20 bytes, non-ASCII) → `Err`.
   Every rejection test asserts `Err(TimeError::MalformedIsoTimestamp { input: <the input string> })`.

### Step 5 — Create `src/time/time_error.rs`

```rust
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeError {
    BothSegmentsHidden,
    MalformedIsoTimestamp { input: String },
}
```

- `impl Display for TimeError`, `match self`:
  - `BothSegmentsHidden` → `write!(formatter, "hours and seconds cannot both be hidden")`
  - `MalformedIsoTimestamp { input }` → `write!(formatter, "malformed ISO UTC timestamp: {input}")`
- `impl Error for TimeError {}`

Tests:
- `both_hidden_message_mentions_hours`: `BothSegmentsHidden.to_string()` contains `"hours"`.
- `malformed_message_contains_input`: the error built with input `"bad"` has a message containing `"bad"`.

### Step 6 — Create `src/time/segment_visibility.rs`

```rust
use crate::time::TimeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentVisibility {
    show_hours: bool,
    show_seconds: bool,
}
```

Methods:
- `pub fn new(show_hours: bool, show_seconds: bool) -> Result<SegmentVisibility, TimeError>`: `if both_segments_hidden(show_hours, show_seconds) { Err(TimeError::BothSegmentsHidden) } else { Ok(SegmentVisibility { show_hours, show_seconds }) }`
- `pub fn all_visible() -> SegmentVisibility`: returns `SegmentVisibility { show_hours: true, show_seconds: true }`.
- `pub fn shows_hours(self) -> bool`
- `pub fn shows_seconds(self) -> bool`
- Private free function: `fn both_segments_hidden(show_hours: bool, show_seconds: bool) -> bool { !show_hours && !show_seconds }`

Rules: the struct has no `Default` derive, no public fields, and no public constructor other than `new` and `all_visible`. Minutes are not represented at all.

Tests (module `tests`):
- `all_visible_shows_hours_and_seconds`
- `hours_hidden_is_accepted`: `new(false, true)` is `Ok`; `shows_hours()` is false; `shows_seconds()` is true.
- `seconds_hidden_is_accepted`: `new(true, false)` is `Ok`; `shows_hours()` is true; `shows_seconds()` is false.
- `both_hidden_is_rejected`: `new(false, false) == Err(TimeError::BothSegmentsHidden)`.
- `all_visible_equals_new_true_true`: `all_visible() == SegmentVisibility::new(true, true).unwrap()`.

### Step 7 — Create `src/time/hhmmss.rs`

Imports: `use crate::time::SegmentVisibility;` only.

Private constants (unsigned, because the formatter works on `u64`):
- `SECONDS_PER_HOUR_UNSIGNED: u64 = 3_600`
- `SECONDS_PER_MINUTE_UNSIGNED: u64 = 60`

Private struct (private fields):
```rust
struct HhMmSsParts {
    hours: u64,
    minutes: u64,
    seconds: u64,
}
```
- `fn from_total_seconds(total_seconds: u64) -> HhMmSsParts`: hours = `total_seconds / SECONDS_PER_HOUR_UNSIGNED`; minutes = `(total_seconds % SECONDS_PER_HOUR_UNSIGNED) / SECONDS_PER_MINUTE_UNSIGNED`; seconds = `total_seconds % SECONDS_PER_MINUTE_UNSIGNED`.
- `fn visible_segment_texts(&self, visibility: SegmentVisibility) -> Vec<String>`:
  - `let mut segments = Vec::new();`
  - `if visibility.shows_hours() { segments.push(format!("{:02}", self.hours)); }`
  - `segments.push(format!("{:02}", self.minutes));`
  - `if visibility.shows_seconds() { segments.push(format!("{:02}", self.seconds)); }`
  - return `segments`
- `fn render(&self, visibility: SegmentVisibility) -> String`: `self.visible_segment_texts(visibility).join(":")`

Public function:
- `pub fn format_hhmmss(total_seconds: i64, visibility: SegmentVisibility) -> String`:
  - `let body = HhMmSsParts::from_total_seconds(total_seconds.unsigned_abs()).render(visibility);`
  - `if total_seconds < 0 { format!("-{body}") } else { body }`

Tests (module `tests`, `use super::*;`, may use `unwrap()`):
- `all_visible_renders_full_hhmmss`: `format_hhmmss(3_723, all_visible())` == `"01:02:03"`.
- `hours_hidden_renders_mmss`: `format_hhmmss(3_723, new(false, true))` == `"02:03"`.
- `seconds_hidden_renders_hhmm`: `format_hhmmss(3_723, new(true, false))` == `"01:02"`.
- `zero_renders_all_zero_segments`: `format_hhmmss(0, all_visible())` == `"00:00:00"`.
- `hours_above_99_keep_all_digits`: `format_hhmmss(360_000, all_visible())` == `"100:00:00"`.
- `minutes_only_visible_with_hours_hidden_pads_minutes`: `format_hhmmss(59, new(false, true))` == `"00:59"`.
- `negative_total_gets_minus_prefix`: `format_hhmmss(-61, all_visible())` == `"-00:01:01"`.
- `negative_total_with_hours_hidden`: `format_hhmmss(-61, new(false, true))` == `"-01:01"`.

### Step 8 — Create `src/time/mod.rs`

Content:
```rust
mod civil_date;
mod hhmmss;
mod iso_date_time;
mod segment_visibility;
mod time_error;
mod time_units;

pub use hhmmss::format_hhmmss;
pub use iso_date_time::{format_iso_utc, parse_iso_utc};
pub use segment_visibility::SegmentVisibility;
pub use time_error::TimeError;
pub use time_units::{SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
```

### Step 9 — Edit `src/lib.rs`

Add the line `pub mod time;` directly after `pub mod domain;`. Do not change the existing doc comment.

### Step 10 — Edit `src/domain/mod.rs`

- Delete the line `mod iso_date_time;`.
- Delete the line `pub use iso_date_time::format_iso_utc;`.
- Keep every other line in order.

### Step 11 — Edit `src/domain/timer.rs`

- In the `use crate::domain::{ ... };` block (lines 1–4), remove the entry `format_iso_utc,`.
- Directly below that block, add the line `use crate::time::format_iso_utc;`.
- No other change in this file.

### Step 12 — Edit `src/domain/initial_offset.rs`

- Delete the two lines `const SECONDS_PER_HOUR: i64 = 3_600;` and `const SECONDS_PER_MINUTE: i64 = 60;`.
- Add after the existing `use crate::domain::domain_error::DomainError;` line: `use crate::time::{SECONDS_PER_HOUR, SECONDS_PER_MINUTE};`.
- Leave `MINUTES_LIMIT`, `SECONDS_LIMIT` and all other code unchanged.

### Step 13 — Container gate

1. Call `alpine-vm_vm_status`. If the VM is not running or not reachable, stop and return to the caller.
2. Call `alpine-vm_vm_run_command` with command `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` and `timeoutMs` 900000.
3. Gate: exit code `0` AND output contains `ALL CHECKS PASSED`. Cargo stderr may be missing from MCP output; the exit code is authoritative.
4. On failure: read the newest file in `logs/checks/` via `alpine-vm_vm_run_command` with `cat`, fix only in-scope files from this plan, and re-run. Maximum 3 attempts; then stop and return to the caller.
5. Never run cargo on the Windows host.

Failure hints:
- `unresolved import crate::domain::unix_seconds` → use `crate::domain::UnixSeconds`.
- `module iso_date_time is private` → Step 10 was not applied.
- Unused import under clippy `-D warnings` → remove it (typical: `SECONDS_PER_*` left in `hhmmss.rs`).
- Dead code in `civil_date.rs` → every `pub(super)` item must be used.
- `cargo fmt --check` failure → format in-container with `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`, then re-run the gate.

### Step 14 — Commit

1. `git status`. Confirm the changed set is exactly:
   - modified: `src/lib.rs`, `src/domain/mod.rs`, `src/domain/timer.rs`, `src/domain/initial_offset.rs`, `src/time/iso_date_time.rs` (renamed from `src/domain/iso_date_time.rs`)
   - new: `src/time/mod.rs`, `src/time/time_units.rs`, `src/time/time_error.rs`, `src/time/segment_visibility.rs`, `src/time/hhmmss.rs`, `src/time/civil_date.rs`
   - Excluded: `.kilo/plans/` files, the TODO file, `.agent/`, `docs/`, `Cargo.toml`, `Cargo.lock`, `logs/`, `target/`.
2. Re-read `.gitignore`; confirm none of the staged paths match it.
3. `git add src/lib.rs src/domain/mod.rs src/domain/timer.rs src/domain/initial_offset.rs src/domain/iso_date_time.rs src/time`
4. `git status`. Confirm the staged set equals the list in step 1.
5. `git commit -m "feat(time): add segment visibility, HHMMSS formatting and ISO parsing"`
6. Do not push, amend, tag, switch or create branches, change git config, or bump the version.
7. `git log --oneline -1` to confirm the commit.

## 3. Style checklist (self-check before Step 13)

- Every file is at or below 200 lines in total.
- Every function body is at or below 50 lines.
- Every function has at most 2 parameters. The only exception is the `CivilDateParts` DTO, which bundles the three date fields.
- Nesting depth is at most 2. Extract helpers instead of nesting deeper.
- Every `if` / `while` condition is a single boolean section. Compound logic goes into a named helper (`both_segments_hidden`, `has_valid_layout`, `separators_match`, `is_valid_*`).
- No magic numbers in logic. Every calendar, clock and layout value is a named constant. Test code may use literal values.
- Struct fields are private, except the `CivilDateParts` DTO (`pub(super)`, documented in Step 3).
- No commented-out code. No inline explanatory comments; names carry the meaning. A one-line `//!` in `src/time/mod.rs` is allowed.
- No `unwrap`, `expect` or `panic!` in non-test code.
- No new crates. `Cargo.toml` and `Cargo.lock` are untouched.

## 4. Acceptance criteria

Task 2 bullet 1: format any timer value as HH:MM:SS with configurable HH and SS visibility; MM always shown; HH and SS never hidden together, enforced by a validated type.
- AC-1: `SegmentVisibility::new(false, false)` returns `Err(TimeError::BothSegmentsHidden)`.
- AC-2: `format_hhmmss` produces `HH:MM:SS`, `MM:SS` and `HH:MM` as specified in the tests of Step 7.
- AC-3: `format_hhmmss` accepts any `i64`, including zero, values above 99 hours and negatives (`-` prefix).
- AC-4: no public path creates a `SegmentVisibility` that bypasses `new` (private fields, no `Default`, no public struct literal).

Task 2 bullet 2: ISO date/time formatting and parsing helpers for storage and display.
- AC-5: `format_iso_utc` behaves as before and its four existing tests pass at the new location.
- AC-6: `parse_iso_utc` accepts only `YYYY-MM-DDTHH:MM:SSZ` and round-trips with `format_iso_utc`.
- AC-7: every invalid input listed in Step 4 returns `TimeError::MalformedIsoTimestamp` and never panics.
- AC-8: `Timer::display_name` returns the same strings; the existing `timer.rs` tests pass unchanged.

Global:
- AC-9: container gate exit code 0 and `ALL CHECKS PASSED`.
- AC-10: the only `SECONDS_PER_*` signed definitions in `src/` are in `src/time/time_units.rs`. `hhmmss.rs` uses the `*_UNSIGNED` names.
- AC-11: `src/domain/iso_date_time.rs` no longer exists.
- AC-12: the commit contains exactly the paths in Step 14 and uses the exact message.

## 5. Scope exclusions

- No UI code, no `main.rs` change, no egui types in `src/time/`.
- No persistence, no `Cargo.toml` / `Cargo.lock` change, no new crate.
- No changes to `DomainError`, `Timer` behaviour, `elapsed.rs`, `timer_transitions.rs`, `unix_seconds.rs`.
- No edits to `.agent/` (including `project-structure.md` and `architecture.md`), `docs/`, `CHANGELOG.md`, `README.md`. These belong to Task 5. Known gap: `.agent/project-structure.md` stays stale until Task 5.
- No timezone or local-time handling, no leap seconds, no negative-year ISO support, no MM-only rendering.
- No TODO `[DONE]` marking (done by the caller in 4.6), no version bump, no branch operations, no push.

## 6. Risks

- R1: `domain` ↔ `time` mutual module reference. Legal in Rust; accepted by D8.
- R2: byte-level parsing. Only `as_bytes()` and `get()` are used; `rejects_multibyte_input_without_panicking` guards it.
- R3: calendar algorithm port. Guarded by the epoch, year-2000 and round-trip tests in Step 3 and the round-trip test in Step 4.
- R4: clippy `-D warnings`. Watch for unused imports, dead code and `manual_range_contains` (already avoided by `(a..=b).contains(&x)`).
- R5: line budget. If `src/time/iso_date_time.rs` exceeds 200 lines, the only permitted split is: move `IsoFields`, `read_iso_fields` and its helpers into `src/time/iso_fields.rs`, declare `mod iso_fields;` in `src/time/mod.rs`, and re-run the gate. Any other split requires a return to the caller.

## 7. Caller handoff

After Step 14, return to the caller with: the commit hash, the gate result line, the list of changed files, and confirmation that Task 2 is ready for review (4.3).
