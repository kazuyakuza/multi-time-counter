#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnixSeconds(i64);

impl UnixSeconds {
    pub fn new(seconds_since_epoch: i64) -> Self {
        Self(seconds_since_epoch)
    }

    pub fn value(self) -> i64 {
        self.0
    }

    pub fn checked_minus_seconds(self, seconds: i64) -> Option<UnixSeconds> {
        self.0.checked_sub(seconds).map(UnixSeconds)
    }

    pub fn seconds_since(self, earlier: UnixSeconds) -> i64 {
        self.0 - earlier.0
    }
}
