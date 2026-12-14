//! Named SQL statements for repository reads and writes. All DML and query SQL
//! lives only here; DDL lives only in `schema.rs` (plan decision D9).

pub(super) const INSERT_TIMER_SQL: &str = "INSERT INTO timers (name, comment, state, created_at, started_at, stopped_at, timezone, initial_offset_seconds, hourly_rate, currency_symbol) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)";

pub(super) const INSERT_TIMER_EVENT_SQL: &str = "INSERT INTO timer_events (timer_id, sequence_number, event_type, occurred_at) VALUES (?1, ?2, ?3, ?4)";

pub(super) const UPDATE_TIMER_STATE_SQL: &str =
    "UPDATE timers SET state = ?2, stopped_at = ?3 WHERE id = ?1";

pub(super) const UPDATE_TIMER_DETAILS_SQL: &str =
    "UPDATE timers SET name = ?2, comment = ?3 WHERE id = ?1";

pub(super) const SELECT_TIMER_BY_ID_SQL: &str = "SELECT name, comment, state, created_at, started_at, stopped_at, timezone, initial_offset_seconds, hourly_rate FROM timers WHERE id = ?1";

pub(super) const SELECT_TIMER_IDS_BY_STATE_SQL: &str =
    "SELECT id FROM timers WHERE state = ?1 ORDER BY id";

pub(super) const SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL: &str =
    "SELECT id FROM timers WHERE state = ?1 ORDER BY stopped_at DESC, id DESC";

pub(super) const SELECT_EVENTS_BY_TIMER_SQL: &str =
    "SELECT event_type, occurred_at FROM timer_events WHERE timer_id = ?1 ORDER BY sequence_number";

pub(super) const SELECT_SETTING_VALUE_SQL: &str = "SELECT value FROM settings WHERE key = ?1";

pub(super) const UPSERT_SETTING_SQL: &str =
    "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value";

pub(super) const SELECT_CHECKPOINT_SQL: &str =
    "SELECT active_timer_id, snapshot_state, saved_at FROM checkpoint WHERE id = ?1";

pub(super) const UPSERT_CHECKPOINT_SQL: &str = "INSERT INTO checkpoint (id, active_timer_id, snapshot_state, saved_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT (id) DO UPDATE SET active_timer_id = excluded.active_timer_id, snapshot_state = excluded.snapshot_state, saved_at = excluded.saved_at";

pub(super) const DELETE_CHECKPOINT_SQL: &str = "DELETE FROM checkpoint WHERE id = ?1";

#[cfg(test)]
pub(super) const COUNT_EVENTS_BY_TIMER_SQL: &str =
    "SELECT COUNT(*) FROM timer_events WHERE timer_id = ?1";

#[cfg(test)]
pub(super) const DELETE_TIMER_SQL: &str = "DELETE FROM timers WHERE id = ?1";
