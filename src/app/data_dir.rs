//! Data-directory resolution for the SQLite database file.

use std::path::PathBuf;

use super::boot_error::BootError;

pub const DATABASE_FILE_NAME: &str = "tempusdeck.sqlite3";
const APP_DIR_NAME: &str = "TempusDeck";
const APPDATA_ENV: &str = "APPDATA";

/// Pure resolver: the `APPDATA` env value is injected by the caller so the
/// mapping is testable on any platform. A present, non-blank value selects
/// `<APPDATA>\TempusDeck`; anything else falls back to the current directory.
pub fn resolve_data_dir(appdata_env: Option<&str>) -> PathBuf {
    appdata_env
        .filter(|base| !base.trim().is_empty())
        .map(|base| PathBuf::from(base).join(APP_DIR_NAME))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Boot resolver: reads the real environment and creates the directory if missing.
pub fn boot_data_dir() -> Result<PathBuf, BootError> {
    let directory = resolve_data_dir(std::env::var(APPDATA_ENV).ok().as_deref());
    std::fs::create_dir_all(&directory).map_err(BootError::DataDir)?;
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appdata_base_yields_tempusdeck_subdirectory() {
        let directory = resolve_data_dir(Some("/tmp/fake-appdata"));
        assert_eq!(
            directory,
            PathBuf::from("/tmp/fake-appdata").join("TempusDeck")
        );
    }

    #[test]
    fn missing_env_falls_back_to_current_directory() {
        assert_eq!(resolve_data_dir(None), PathBuf::from("."));
    }

    #[test]
    fn blank_env_falls_back_to_current_directory() {
        assert_eq!(resolve_data_dir(Some("   ")), PathBuf::from("."));
    }
}
