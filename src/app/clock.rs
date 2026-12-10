//! The single system-clock call site: `SystemTime::now()` mapped to `UnixSeconds`.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::UnixSeconds;

pub fn now_unix() -> UnixSeconds {
    unix_seconds_of(SystemTime::now())
}

fn unix_seconds_of(system_time: SystemTime) -> UnixSeconds {
    let seconds_since_epoch = system_time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64);
    UnixSeconds::new(seconds_since_epoch)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn epoch_maps_to_zero() {
        assert_eq!(unix_seconds_of(UNIX_EPOCH), UnixSeconds::new(0));
    }

    #[test]
    fn duration_after_epoch_maps_to_whole_seconds() {
        let one_minute_after_epoch = UNIX_EPOCH + Duration::from_secs(61);
        assert_eq!(
            unix_seconds_of(one_minute_after_epoch),
            UnixSeconds::new(61)
        );
    }

    #[test]
    fn clock_before_epoch_is_clamped_to_zero() {
        let before_epoch = UNIX_EPOCH.checked_sub(Duration::from_secs(1)).unwrap();
        assert_eq!(unix_seconds_of(before_epoch), UnixSeconds::new(0));
    }
}
