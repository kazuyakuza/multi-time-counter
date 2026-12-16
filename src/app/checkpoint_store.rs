//! egui-free crash-checkpoint store: owns `CheckpointRepository`, performs the
//! sole boot `load`, caches the stale startup decision, tracks the in-memory
//! cadence/retry baselines, saves due timestamp-only snapshots and clears on
//! clean exit. No eframe/egui import and no wall-clock call — every `now` is
//! supplied by the caller (spec 3.2, R15).

use crate::domain::{TimerState, UnixSeconds};
use crate::persistence::{CheckpointRepository, CheckpointSnapshot, StorageError};

/// Nonvisual cadence/staleness constant; never in `style.rs`, never duplicated
/// in the dialog, never replaced by a duration literal at call sites (spec 3.2).
const CHECKPOINT_INTERVAL_SECONDS: i64 = 300;

pub struct CheckpointStore {
    repository: CheckpointRepository,
    last_saved_at: Option<UnixSeconds>,
    last_save_attempt_at: Option<UnixSeconds>,
    startup_crash_checkpoint: Option<CheckpointSnapshot>,
}

impl CheckpointStore {
    /// Exactly one repository `load`. Seeds both cadence baselines from the
    /// loaded `saved_at`; caches the loaded snapshot only when stale. Errors
    /// propagate to boot (R2/R3).
    pub fn new(repository: CheckpointRepository, now: UnixSeconds) -> Result<Self, StorageError> {
        let loaded = repository.load()?;
        let last_saved_at = loaded.map(|snapshot| snapshot.saved_at);
        let startup_crash_checkpoint =
            loaded.filter(|snapshot| interval_reached(now, snapshot.saved_at));
        Ok(Self {
            repository,
            last_saved_at,
            last_save_attempt_at: last_saved_at,
            startup_crash_checkpoint,
        })
    }

    /// Cached `Copy` boot decision; never queries SQLite, never recomputes
    /// against a later clock (R3/R8).
    pub(crate) fn startup_crash_checkpoint(&self) -> Option<CheckpointSnapshot> {
        self.startup_crash_checkpoint
    }

    /// R4 scheduling: no RUNNING timers → `Ok(false)` with no write and no
    /// baseline change; otherwise attempt only when the attempt baseline is
    /// ≥ 300 s old (or `None`). Success sets BOTH baselines to `now` and
    /// returns `Ok(true)`; failure sets ONLY the attempt baseline and
    /// returns the error (300-second write-failure throttle, R6).
    pub(crate) fn save_if_due(
        &mut self,
        has_running_timers: bool,
        now: UnixSeconds,
    ) -> Result<bool, StorageError> {
        if !has_running_timers {
            return Ok(false);
        }
        if !self.save_is_due(now) {
            return Ok(false);
        }
        self.attempt_save(now)
    }

    /// One repository `clear` even when no row exists; on success resets
    /// every cached cadence/startup value (R7, test 7).
    pub(crate) fn clear(&mut self) -> Result<(), StorageError> {
        self.repository.clear()?;
        self.last_saved_at = None;
        self.last_save_attempt_at = None;
        self.startup_crash_checkpoint = None;
        Ok(())
    }

    fn save_is_due(&self, now: UnixSeconds) -> bool {
        self.last_save_attempt_at
            .is_none_or(|baseline| interval_reached(now, baseline))
    }

    fn attempt_save(&mut self, now: UnixSeconds) -> Result<bool, StorageError> {
        let outcome = self.repository.save(timestamp_only_snapshot(now));
        match outcome {
            Ok(()) => {
                self.last_saved_at = Some(now);
                self.last_save_attempt_at = Some(now);
                Ok(true)
            }
            Err(error) => {
                self.last_save_attempt_at = Some(now);
                Err(error)
            }
        }
    }
}

/// Timestamp-only crash marker (R1): the id/state columns are schema
/// placeholders; only `saved_at` is meaningful.
fn timestamp_only_snapshot(now: UnixSeconds) -> CheckpointSnapshot {
    CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Running,
        saved_at: now,
    }
}

/// The single staleness/cadence predicate: `now - since >= 300` (D2/R3/R4).
/// A future `since` yields a negative diff and is never true.
fn interval_reached(now: UnixSeconds, since: UnixSeconds) -> bool {
    now.seconds_since(since) >= CHECKPOINT_INTERVAL_SECONDS
}

#[cfg(test)]
impl CheckpointStore {
    /// Fresh empty in-memory store seeded with the given boot instant; used by
    /// every `AppStateSources` fixture (spec 3.1) so the SQLite/
    /// `CheckpointRepository` construction chain lives in exactly one place.
    pub(crate) fn in_memory(now: UnixSeconds) -> Result<Self, StorageError> {
        let connection =
            rusqlite::Connection::open_in_memory().map_err(StorageError::from_rusqlite)?;
        let repository = CheckpointRepository::new(connection)?;
        Self::new(repository, now)
    }
}

#[cfg(test)]
#[path = "checkpoint_store_tests.rs"]
mod tests;
