//! egui-free exit-behavior setting: the canonical four-variant enum, the pure
//! close directive and the boot-owned store over `SettingsRepository`. One
//! boot `get`; a missing/malformed row selects and persists the canonical
//! default; every later read is cached memory. No egui import, no clock.

use crate::persistence::{SettingsRepository, StorageError};

const EXIT_BEHAVIOR_KEY: &str = "exit.behavior";

/// Persisted exit-behavior option (spec §3.2). `Copy` so the shell caches it
/// by value in `with_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ExitBehavior {
    Close,
    #[default]
    Notify,
    PauseAll,
    StopAll,
}

impl ExitBehavior {
    /// Strict canonical parser: no trimming, no case folding (R1).
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "close" => Some(Self::Close),
            "notify" => Some(Self::Notify),
            "pause_all" => Some(Self::PauseAll),
            "stop_all" => Some(Self::StopAll),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Notify => "notify",
            Self::PauseAll => "pause_all",
            Self::StopAll => "stop_all",
        }
    }

    /// The only option/running decision table used by the shell (R4).
    pub(crate) fn close_directive(self, has_running_timers: bool) -> ExitDirective {
        if !has_running_timers {
            return ExitDirective::CloseDirectly;
        }
        match self {
            Self::Close => ExitDirective::CloseDirectly,
            Self::Notify => ExitDirective::ShowConfirmation,
            Self::PauseAll => ExitDirective::PauseRunningAndClose,
            Self::StopAll => ExitDirective::StopRunningAndClose,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitDirective {
    CloseDirectly,
    ShowConfirmation,
    PauseRunningAndClose,
    StopRunningAndClose,
}

pub struct ExitBehaviorStore {
    repository: SettingsRepository,
    behavior: ExitBehavior,
}

impl ExitBehaviorStore {
    /// Exactly one boot `get` (R2). A valid row wins without a write; a
    /// missing/malformed row selects the default and writes one canonical
    /// row through `save` before the window opens. Storage failures
    /// propagate to boot.
    pub fn new(repository: SettingsRepository) -> Result<Self, StorageError> {
        let stored = repository.get(EXIT_BEHAVIOR_KEY)?;
        let parsed = stored.as_deref().and_then(ExitBehavior::parse);
        let mut store = Self {
            repository,
            behavior: parsed.unwrap_or_default(),
        };
        if parsed.is_none() {
            store.save(ExitBehavior::default())?;
        }
        Ok(store)
    }

    /// Cached `Copy` value; never queries SQLite (R2).
    pub(crate) fn behavior(&self) -> ExitBehavior {
        self.behavior
    }

    /// One repository upsert; the cache updates ONLY after success (§3.3).
    /// Boot default materialization uses this; Wave 5 UI will call it later.
    pub(crate) fn save(&mut self, behavior: ExitBehavior) -> Result<(), StorageError> {
        self.repository.set(EXIT_BEHAVIOR_KEY, behavior.as_str())?;
        self.behavior = behavior;
        Ok(())
    }
}

#[cfg(test)]
#[path = "exit_behavior_tests.rs"]
mod tests;
