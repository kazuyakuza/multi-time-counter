//! Test-only helpers shared by every settings persistence test: unique
//! gitignored `target/settings-tests/` directories and portable field lookup.
//! Fixture directories are cleared best-effort at creation so a reused
//! container PID can never boot a test over a previous run's leftover file.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) fn unique_settings_directory(kind: &str) -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory = PathBuf::from("target/settings-tests").join(format!(
        "{kind}-{}-{}",
        std::process::id(),
        id
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

pub(crate) fn field_value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .rev()
        .find(|(field_key, _)| field_key == key)
        .map(|(_, value)| value.as_str())
}
