//! Timer persistence: save, load, list and timestamped transitions.

use rusqlite::{params, Connection, Transaction};

use super::event_insert::EventInsert;
use super::schema::prepare_connection;
use super::statements::{
    INSERT_TIMER_EVENT_SQL, INSERT_TIMER_SQL, UPDATE_TIMER_DETAILS_SQL, UPDATE_TIMER_STATE_SQL,
};
use super::storage_codes::{encode_kind, encode_state, encode_timestamp};
use super::storage_error::StorageError;
use super::stored_timer::StoredTimer;
use super::timer_details_update::TimerDetailsUpdate;
use super::timer_reader;
use super::timer_transition::TimerTransition;
use super::timer_update_error::TimerUpdateError;
use crate::domain::{DomainError, HourlyRate, Timer, TimerAction, TimerState};

/// Owns one SQLite connection. Every write (`save`, `apply_transition`) runs
/// inside a single transaction, so an early `return` drops it and rolls back
/// atomically. All timestamps arrive from the caller; persistence never reads
/// a clock, which keeps writes reproducible and unit-testable.
pub struct TimerRepository {
    connection: Connection,
}

impl TimerRepository {
    pub fn new(mut connection: Connection) -> Result<Self, StorageError> {
        prepare_connection(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn save(&mut self, timer: &Timer) -> Result<i64, StorageError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(StorageError::from_rusqlite)?;
        let timer_id = insert_timer_row(&transaction, timer)?;
        for (index, event) in timer.events().iter().enumerate() {
            insert_event(
                &transaction,
                EventInsert {
                    timer_id,
                    sequence_number: index as i64,
                    event: *event,
                },
            )?;
        }
        transaction.commit().map_err(StorageError::from_rusqlite)?;
        Ok(timer_id)
    }

    pub fn load_by_id(&self, timer_id: i64) -> Result<Option<StoredTimer>, StorageError> {
        timer_reader::load_stored_timer(&self.connection, timer_id)
    }

    pub fn list_by_state(&self, state: TimerState) -> Result<Vec<StoredTimer>, StorageError> {
        let timer_ids = timer_reader::load_timer_ids_by_state(&self.connection, state)?;
        timer_ids
            .into_iter()
            .map(|timer_id| load_existing(&self.connection, timer_id))
            .collect()
    }

    pub fn apply_transition(
        &mut self,
        transition: TimerTransition,
    ) -> Result<(), TimerUpdateError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(StorageError::from_rusqlite)?;
        let mut timer = load_timer_for_update(&transaction, transition.timer_id)?;
        let previous_event_count = timer.events().len();
        dispatch_action(&mut timer, transition)?;
        let latest_event = timer
            .events()
            .last()
            .copied()
            .ok_or(StorageError::MissingRow {
                entity: "timer event",
            })?;
        insert_event(
            &transaction,
            EventInsert {
                timer_id: transition.timer_id,
                sequence_number: previous_event_count as i64,
                event: latest_event,
            },
        )?;
        transaction
            .execute(
                UPDATE_TIMER_STATE_SQL,
                params![
                    transition.timer_id,
                    encode_state(timer.state()),
                    timer.stopped_at().map(encode_timestamp),
                ],
            )
            .map_err(StorageError::from_rusqlite)?;
        transaction.commit().map_err(StorageError::from_rusqlite)?;
        Ok(())
    }

    /// Transactional name/comment-only update: loads the existing timer, calls
    /// ONLY `rename`/`set_comment` (their normalization trims text and maps
    /// blank/whitespace values to `None`), updates only the name/comment
    /// columns, and commits. No event row is inserted and no state, rate,
    /// timezone or lifecycle timestamp is read or changed (R15/V70).
    pub fn update_details(&mut self, update: TimerDetailsUpdate) -> Result<(), TimerUpdateError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(StorageError::from_rusqlite)?;
        let mut timer = load_timer_for_update(&transaction, update.timer_id)?;
        timer.rename(Some(update.name));
        timer.set_comment(Some(update.comment));
        transaction
            .execute(
                UPDATE_TIMER_DETAILS_SQL,
                params![update.timer_id, timer.name(), timer.comment()],
            )
            .map_err(StorageError::from_rusqlite)?;
        transaction.commit().map_err(StorageError::from_rusqlite)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn connection(&self) -> &Connection {
        &self.connection
    }
}

fn insert_timer_row(transaction: &Transaction<'_>, timer: &Timer) -> Result<i64, StorageError> {
    let initial_offset_seconds = timer.created_at().seconds_since(timer.started_at());
    transaction
        .execute(
            INSERT_TIMER_SQL,
            params![
                timer.name(),
                timer.comment(),
                encode_state(timer.state()),
                encode_timestamp(timer.created_at()),
                encode_timestamp(timer.started_at()),
                timer.stopped_at().map(encode_timestamp),
                timer.timezone(),
                initial_offset_seconds,
                timer.hourly_rate().map(HourlyRate::amount),
            ],
        )
        .map_err(StorageError::from_rusqlite)?;
    Ok(transaction.last_insert_rowid())
}

fn insert_event(transaction: &Transaction<'_>, insert: EventInsert) -> Result<(), StorageError> {
    transaction
        .execute(
            INSERT_TIMER_EVENT_SQL,
            params![
                insert.timer_id,
                insert.sequence_number,
                encode_kind(insert.event.kind()),
                encode_timestamp(insert.event.at()),
            ],
        )
        .map(|_| ())
        .map_err(StorageError::from_rusqlite)
}

fn load_existing(connection: &Connection, timer_id: i64) -> Result<StoredTimer, StorageError> {
    timer_reader::load_stored_timer(connection, timer_id)?
        .ok_or(StorageError::MissingRow { entity: "timer" })
}

fn load_timer_for_update(
    transaction: &Transaction<'_>,
    timer_id: i64,
) -> Result<Timer, StorageError> {
    load_existing(transaction, timer_id).map(StoredTimer::into_timer)
}

fn dispatch_action(timer: &mut Timer, transition: TimerTransition) -> Result<(), DomainError> {
    match transition.action {
        TimerAction::Pause => timer.pause(transition.at),
        TimerAction::Resume => timer.resume(transition.at),
        TimerAction::Stop => timer.stop(transition.at),
    }
}
