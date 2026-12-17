//! Portable `tempusdeck-settings.txt` backend (D1/D2): a versioned, std-only
//! `key=value` file resolved beside the executable with a data-dir fallback.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::settings::settings_codec::encode_snapshot;
use crate::settings::AppSettings;

pub const PORTABLE_SETTINGS_FILE_NAME: &str = "tempusdeck-settings.txt";
pub const APPDATA_ENV_NAME: &str = "APPDATA";

const PORTABLE_FORMAT_VERSION: &str = "1";
const VERSION_KEY: &str = "version";
const APP_DIR_NAME: &str = "TempusDeck";
const TEMP_FILE_EXTENSION: &str = "tmp";

/// Pure resolver: exe-directory first, `%APPDATA%\TempusDeck` second, then the
/// current directory. Both inputs are injected so the policy is testable.
pub fn resolve_settings_file(exe_directory: Option<&Path>, appdata_env: Option<&str>) -> PathBuf {
    if let Some(directory) = exe_directory.filter(|path| !path.as_os_str().is_empty()) {
        return directory.join(PORTABLE_SETTINGS_FILE_NAME);
    }
    if let Some(base) = appdata_env.filter(|value| !value.trim().is_empty()) {
        return PathBuf::from(base)
            .join(APP_DIR_NAME)
            .join(PORTABLE_SETTINGS_FILE_NAME);
    }
    PathBuf::from(".").join(PORTABLE_SETTINGS_FILE_NAME)
}

/// A missing file contributes nothing; an existing unreadable file is logged
/// and contributes nothing (never blocks boot).
pub(crate) fn read_portable_fields(path: &Path) -> Vec<(String, String)> {
    match fs::read_to_string(path) {
        Ok(text) => parse_portable_text(&text).unwrap_or_default(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            eprintln!("Failed to read portable settings: {error}");
            Vec::new()
        }
    }
}

/// First line must be `version=1`; every later line splits at the first `=`.
pub(crate) fn parse_portable_text(text: &str) -> Option<Vec<(String, String)>> {
    let mut lines = text.lines();
    let version_line = lines.next()?;
    if version_line != format!("{VERSION_KEY}={PORTABLE_FORMAT_VERSION}") {
        return None;
    }
    Some(lines.filter_map(parse_field_line).collect())
}

fn parse_field_line(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once('=')?;
    Some((key.to_string(), value.to_string()))
}

/// Complete-snapshot temp+rename replacement. The temp file is best-effort
/// removed on failure; if the rename fails the previous file stays intact.
pub(crate) fn write_portable_snapshot(
    path: &Path,
    settings: &AppSettings,
) -> Result<(), io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = temp_path_for(path);
    let result = write_temp_and_rename(&temp, path, settings);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn temp_path_for(path: &Path) -> PathBuf {
    match path.file_name() {
        Some(name) => path.with_file_name(format!(
            "{}.{}",
            name.to_string_lossy(),
            TEMP_FILE_EXTENSION
        )),
        None => path.with_extension(TEMP_FILE_EXTENSION),
    }
}

fn write_temp_and_rename(
    temp: &Path,
    target: &Path,
    settings: &AppSettings,
) -> Result<(), io::Error> {
    fs::write(temp, encode_portable_text(settings))?;
    fs::rename(temp, target)
}

fn encode_portable_text(settings: &AppSettings) -> String {
    let mut text = format!("{VERSION_KEY}={PORTABLE_FORMAT_VERSION}\n");
    for (key, value) in encode_snapshot(settings) {
        text.push_str(&format!("{key}={value}\n"));
    }
    text
}

#[cfg(test)]
#[path = "portable_settings_tests.rs"]
mod tests;
