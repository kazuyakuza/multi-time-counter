//! Pure time helpers: HH:MM:SS rendering with configurable segments, ISO-8601 UTC timestamps and human-readable UTC display text.

mod civil_date;
mod hhmmss;
mod human_date_time;
mod iso_date_time;
mod iso_fields;
mod segment_visibility;
mod time_error;
mod time_units;

pub use hhmmss::format_hhmmss;
pub use human_date_time::format_human_utc;
pub use iso_date_time::{format_iso_utc, parse_iso_utc};
pub use segment_visibility::SegmentVisibility;
pub use time_error::TimeError;
pub use time_units::{SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
