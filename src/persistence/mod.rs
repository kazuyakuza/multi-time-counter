//! SQLite persistence: schema, typed storage errors and repositories.

mod checkpoint_repository;
mod checkpoint_snapshot;
mod event_insert;
mod schema;
mod settings_repository;
mod statements;
mod storage_codes;
mod storage_error;
mod stored_timer;
#[cfg(test)]
mod tests;
mod timer_details_update;
mod timer_reader;
mod timer_repository;
mod timer_transition;
mod timer_update_error;

pub use checkpoint_repository::CheckpointRepository;
pub use checkpoint_snapshot::CheckpointSnapshot;
pub use schema::{apply_schema, enable_foreign_keys, SCHEMA_VERSION};
pub use settings_repository::SettingsRepository;
pub use storage_error::StorageError;
pub use stored_timer::StoredTimer;
pub use timer_details_update::TimerDetailsUpdate;
pub use timer_repository::TimerRepository;
pub use timer_transition::TimerTransition;
pub use timer_update_error::TimerUpdateError;
