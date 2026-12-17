use crate::settings::HourlyRateDefaults;

use super::*;

#[test]
fn session_initializes_from_booted_defaults() {
    let session = SettingsSession::new(&HourlyRateDefaults::default());
    assert_eq!(session.symbol_draft(), "¤");
    assert_eq!(session.rate_draft(), 0.0);
    assert_eq!(session.error(), None);
}

#[test]
fn dirty_candidate_matches_cached_defaults() {
    let cached = HourlyRateDefaults::default();
    let session = SettingsSession::new(&cached);
    assert_eq!(session.defaults_candidate(), Some(cached));
    assert!(session.defaults_candidate().is_some());
}

#[test]
fn invalid_drafts_are_not_a_candidate() {
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    session.set_symbol_draft("   ".to_string());
    assert!(session.defaults_candidate().is_none());
    assert_eq!(session.defaults_candidate(), None);
}

#[test]
fn reconcile_adopts_canonical_values() {
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    session.set_symbol_draft("  € ".to_string());
    session.set_rate_draft(9.5);
    let candidate = session.defaults_candidate().unwrap();
    session.reconcile_defaults(&candidate);
    assert_eq!(session.symbol_draft(), "€");
    assert_eq!(session.rate_draft(), 9.5);
}

#[test]
fn error_lifecycle_record_and_clear() {
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    session.record_error("database settings write failure: disk".to_string());
    assert_eq!(
        session.error(),
        Some("database settings write failure: disk")
    );
    session.clear_error();
    assert_eq!(session.error(), None);
}

#[test]
fn drafts_survive_unrelated_operations() {
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    session.set_symbol_draft("¥".to_string());
    session.set_rate_draft(3.0);
    session.clear_error();
    assert_eq!(session.symbol_draft(), "¥");
    assert_eq!(session.rate_draft(), 3.0);
    assert_eq!(session.defaults_candidate().unwrap().symbol(), "¥");
}
