//! SQLite persistence: schema creation, versioning and typed storage errors.

mod checkpoint_repository;
mod schema;
mod settings_repository;
mod storage_error;
mod timer_repository;

pub use schema::{apply_schema, enable_foreign_keys, SCHEMA_VERSION};
pub use storage_error::StorageError;
