//! Unified, UI-free settings: values, strict codecs, portable file backend
//! and the single cached store. No timer repository, UI or clock access.

mod app_settings;
mod app_settings_store;
mod exit_behavior;
mod hourly_rate_defaults;
mod layout_orientation;
mod portable_settings;
mod settings_codec;

#[cfg(test)]
pub(crate) mod test_helpers;

pub use app_settings_store::{AppSettingsStore, SettingsError};
pub use layout_orientation::LayoutOrientation;
pub use portable_settings::{resolve_settings_file, APPDATA_ENV_NAME};

pub(crate) use app_settings::{AppSettings, AppSettingsParts, SettingsUpdate};
pub(crate) use exit_behavior::ExitBehavior;
pub(crate) use hourly_rate_defaults::is_valid_symbol_text;
pub(crate) use hourly_rate_defaults::HourlyRateDefaults;
#[cfg(test)]
pub(crate) use portable_settings::PORTABLE_SETTINGS_FILE_NAME;
