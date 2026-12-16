//! Egui-free exit-behavior tests (compiled via `#[path]` from
//! `exit_behavior.rs`, spec R19): real in-memory SQLite, no egui context.
//! The child module accesses the parent-private repository/key/codec
//! details, following the `WindowGeometryStore` precedent.

use rusqlite::Connection;

use super::*;

fn in_memory_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

const BEHAVIORS: [(ExitBehavior, &str); 4] = [
    (ExitBehavior::Close, "close"),
    (ExitBehavior::Notify, "notify"),
    (ExitBehavior::PauseAll, "pause_all"),
    (ExitBehavior::StopAll, "stop_all"),
];

#[test]
fn default_and_codec_are_exact() {
    assert_eq!(ExitBehavior::default(), ExitBehavior::Notify);
    for (behavior, text) in BEHAVIORS {
        assert_eq!(behavior.as_str(), text);
        assert_eq!(ExitBehavior::parse(text), Some(behavior));
    }
}

#[test]
fn parse_rejects_noncanonical_values() {
    for text in [
        "",
        "unknown",
        "Notify",
        "NOTIFY",
        "notify ",
        " notify",
        "notify\n",
        "pause-all",
    ] {
        assert_eq!(ExitBehavior::parse(text), None, "{text:?}");
    }
}

#[test]
fn close_directive_covers_running_and_no_running_matrix() {
    for (behavior, _) in BEHAVIORS {
        let expected = match behavior {
            ExitBehavior::Close => ExitDirective::CloseDirectly,
            ExitBehavior::Notify => ExitDirective::ShowConfirmation,
            ExitBehavior::PauseAll => ExitDirective::PauseRunningAndClose,
            ExitBehavior::StopAll => ExitDirective::StopRunningAndClose,
        };
        assert_eq!(behavior.close_directive(true), expected);
        assert_eq!(
            behavior.close_directive(false),
            ExitDirective::CloseDirectly
        );
    }
}

#[test]
fn missing_row_persists_notify_and_survives_reconstruction() {
    let store = ExitBehaviorStore::new(in_memory_settings()).unwrap();
    assert_eq!(store.behavior(), ExitBehavior::Notify);
    let ExitBehaviorStore { repository, .. } = store;
    assert_eq!(
        repository.get(EXIT_BEHAVIOR_KEY).unwrap(),
        Some("notify".to_string())
    );
    let reconstructed = ExitBehaviorStore::new(repository).unwrap();
    assert_eq!(reconstructed.behavior(), ExitBehavior::Notify);
}

#[test]
fn malformed_row_falls_back_and_rewrites_notify() {
    let mut settings = in_memory_settings();
    settings.set(EXIT_BEHAVIOR_KEY, "Notify").unwrap();
    let store = ExitBehaviorStore::new(settings).unwrap();
    assert_eq!(store.behavior(), ExitBehavior::Notify);
    let ExitBehaviorStore { repository, .. } = store;
    assert_eq!(
        repository.get(EXIT_BEHAVIOR_KEY).unwrap(),
        Some("notify".to_string())
    );
    let reconstructed = ExitBehaviorStore::new(repository).unwrap();
    assert_eq!(reconstructed.behavior(), ExitBehavior::Notify);
}

#[test]
fn every_option_save_reconstruct_round_trip() {
    for (behavior, text) in BEHAVIORS {
        let mut store = ExitBehaviorStore::new(in_memory_settings()).unwrap();
        store.save(behavior).unwrap();
        let ExitBehaviorStore { repository, .. } = store;
        assert_eq!(
            repository.get(EXIT_BEHAVIOR_KEY).unwrap(),
            Some(text.to_string())
        );
        let reconstructed = ExitBehaviorStore::new(repository).unwrap();
        assert_eq!(reconstructed.behavior(), behavior);
    }
}

#[test]
fn behavior_is_cached_after_boot_read() {
    let mut settings = in_memory_settings();
    settings.set(EXIT_BEHAVIOR_KEY, "close").unwrap();
    let mut store = ExitBehaviorStore::new(settings).unwrap();
    assert_eq!(store.behavior(), ExitBehavior::Close);
    store
        .repository
        .set(EXIT_BEHAVIOR_KEY, "pause_all")
        .unwrap();
    assert_eq!(store.behavior(), ExitBehavior::Close);
    let ExitBehaviorStore { repository, .. } = store;
    let reconstructed = ExitBehaviorStore::new(repository).unwrap();
    assert_eq!(reconstructed.behavior(), ExitBehavior::PauseAll);
}
