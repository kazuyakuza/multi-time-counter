//! The single cached settings store: one boot resolution (file > DB > default)
//! and the dual save (portable file first, then SQLite). No frame I/O.

use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::path::PathBuf;

use crate::persistence::{SettingsRepository, StorageError};
use crate::settings::portable_settings::{read_portable_fields, write_portable_snapshot};
use crate::settings::settings_codec::{
    self, EXIT_BEHAVIOR_KEY, HOURLY_RATE_DEFAULT_RATE_KEY, HOURLY_RATE_DEFAULT_SYMBOL_KEY,
    HOURLY_RATE_MODE_KEY, LAYOUT_ORIENTATION_KEY, TIME_SEGMENT_VISIBILITY_KEY,
};
use crate::settings::{
    AppSettings, AppSettingsParts, ExitBehavior, HourlyRateDefaults, LayoutOrientation,
    SettingsUpdate,
};

#[derive(Debug)]
pub enum SettingsError {
    PortableWrite(io::Error),
    DatabaseRead(StorageError),
    DatabaseWrite(StorageError),
}

impl Display for SettingsError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        let (label, error): (&str, &dyn Display) = match self {
            SettingsError::PortableWrite(error) => ("portable settings write failure", error),
            SettingsError::DatabaseRead(error) => ("database settings read failure", error),
            SettingsError::DatabaseWrite(error) => ("database settings write failure", error),
        };
        write!(formatter, "{label}: {error}")
    }
}

impl Error for SettingsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            SettingsError::PortableWrite(error) => Some(error),
            SettingsError::DatabaseRead(error) => Some(error),
            SettingsError::DatabaseWrite(error) => Some(error),
        }
    }
}

pub struct AppSettingsStore {
    repository: SettingsRepository,
    portable_path: PathBuf,
    settings: AppSettings,
}

impl AppSettingsStore {
    /// The only production settings load. Zero writes at boot (D3): a valid
    /// portable value wins per field, then SQLite, then the resolved default.
    pub fn boot(
        repository: SettingsRepository,
        portable_path: PathBuf,
    ) -> Result<Self, SettingsError> {
        let file_fields = read_portable_fields(&portable_path);
        let db_values = read_db_values(&repository).map_err(SettingsError::DatabaseRead)?;
        let parts = resolve_parts(&file_fields, db_values);
        Ok(Self {
            repository,
            portable_path,
            settings: AppSettings::from_parts(parts),
        })
    }

    /// Cached frame accessor; never queries SQLite or the file.
    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Clone → apply the granular change → write file → write DB → commit.
    /// The cache is untouched unless every required write succeeds (D4).
    pub(crate) fn update(&mut self, update: SettingsUpdate) -> Result<(), SettingsError> {
        let mut candidate = self.settings.clone();
        candidate.apply_update(&update);
        write_portable_snapshot(&self.portable_path, &candidate)
            .map_err(SettingsError::PortableWrite)?;
        write_db_values(&mut self.repository, &candidate)?;
        self.settings = candidate;
        Ok(())
    }
}

#[derive(Default)]
struct DatabaseSettingsValues {
    segment_visibility: Option<String>,
    layout_orientation: Option<String>,
    exit_behavior: Option<String>,
    hourly_rate_mode: Option<String>,
    default_symbol: Option<String>,
    default_rate: Option<String>,
}

impl DatabaseSettingsValues {
    fn into_pairs(self) -> Vec<(String, String)> {
        [
            (TIME_SEGMENT_VISIBILITY_KEY, self.segment_visibility),
            (LAYOUT_ORIENTATION_KEY, self.layout_orientation),
            (EXIT_BEHAVIOR_KEY, self.exit_behavior),
            (HOURLY_RATE_MODE_KEY, self.hourly_rate_mode),
            (HOURLY_RATE_DEFAULT_SYMBOL_KEY, self.default_symbol),
            (HOURLY_RATE_DEFAULT_RATE_KEY, self.default_rate),
        ]
        .into_iter()
        .filter_map(|(key, value)| value.map(|value| (key.to_string(), value)))
        .collect()
    }
}

fn read_db_values(repository: &SettingsRepository) -> Result<DatabaseSettingsValues, StorageError> {
    Ok(DatabaseSettingsValues {
        segment_visibility: repository.get(TIME_SEGMENT_VISIBILITY_KEY)?,
        layout_orientation: repository.get(LAYOUT_ORIENTATION_KEY)?,
        exit_behavior: repository.get(EXIT_BEHAVIOR_KEY)?,
        hourly_rate_mode: repository.get(HOURLY_RATE_MODE_KEY)?,
        default_symbol: repository.get(HOURLY_RATE_DEFAULT_SYMBOL_KEY)?,
        default_rate: repository.get(HOURLY_RATE_DEFAULT_RATE_KEY)?,
    })
}

fn write_db_values(
    repository: &mut SettingsRepository,
    settings: &AppSettings,
) -> Result<(), SettingsError> {
    for (key, value) in settings_codec::encode_snapshot(settings) {
        repository
            .set(&key, &value)
            .map_err(SettingsError::DatabaseWrite)?;
    }
    Ok(())
}

fn merge_values(
    file_fields: &[(String, String)],
    db_values: DatabaseSettingsValues,
) -> HashMap<String, String> {
    let mut values: HashMap<String, String> = db_values.into_pairs().into_iter().collect();
    for (key, value) in settings_codec::validated_file_fields(file_fields) {
        values.insert(key, value);
    }
    values
}

fn resolve_parts(
    file_fields: &[(String, String)],
    db_values: DatabaseSettingsValues,
) -> AppSettingsParts {
    let values = merge_values(file_fields, db_values);
    let defaults = AppSettings::default();
    AppSettingsParts {
        segment_visibility: values
            .get(TIME_SEGMENT_VISIBILITY_KEY)
            .and_then(|text| settings_codec::decode_segment_visibility(text))
            .unwrap_or_else(|| defaults.segment_visibility()),
        layout_orientation: values
            .get(LAYOUT_ORIENTATION_KEY)
            .and_then(|text| LayoutOrientation::parse(text))
            .unwrap_or_else(|| defaults.layout_orientation()),
        exit_behavior: values
            .get(EXIT_BEHAVIOR_KEY)
            .and_then(|text| ExitBehavior::parse(text))
            .unwrap_or_else(|| defaults.exit_behavior()),
        hourly_rate_mode_enabled: values
            .get(HOURLY_RATE_MODE_KEY)
            .and_then(|text| settings_codec::decode_rate_mode(text))
            .unwrap_or_else(|| defaults.hourly_rate_mode_enabled()),
        hourly_rate_defaults: resolve_defaults(&values, defaults.hourly_rate_defaults().clone()),
    }
}

fn resolve_defaults(
    values: &HashMap<String, String>,
    defaults: HourlyRateDefaults,
) -> HourlyRateDefaults {
    let symbol = values
        .get(HOURLY_RATE_DEFAULT_SYMBOL_KEY)
        .and_then(|text| settings_codec::decode_symbol(text))
        .unwrap_or_else(|| defaults.symbol().to_string());
    let rate = values
        .get(HOURLY_RATE_DEFAULT_RATE_KEY)
        .and_then(|text| settings_codec::decode_rate_amount(text))
        .unwrap_or_else(|| defaults.rate());
    HourlyRateDefaults::new(&symbol, rate.amount()).unwrap_or(defaults)
}

#[cfg(test)]
#[path = "app_settings_store_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "app_settings_store_failure_tests.rs"]
mod failure_tests;
