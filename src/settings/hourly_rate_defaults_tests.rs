use super::*;

#[test]
fn default_symbol_and_rate_are_exact() {
    let defaults = HourlyRateDefaults::default();
    assert_eq!(defaults.symbol(), DEFAULT_MONEY_SYMBOL);
    assert_eq!(defaults.rate().amount(), 0.0);
}

#[test]
fn symbol_is_trimmed_and_canonical() {
    let defaults = HourlyRateDefaults::new("  ¤  ", 1.0).unwrap();
    assert_eq!(defaults.symbol(), "¤");
}

#[test]
fn empty_symbol_rejected() {
    assert!(HourlyRateDefaults::new("", 1.0).is_err());
    assert!(HourlyRateDefaults::new("   ", 1.0).is_err());
}

#[test]
fn control_character_symbols_rejected() {
    for symbol in ["a\u{7}b", "a\nb", "a\tb"] {
        assert!(HourlyRateDefaults::new(symbol, 1.0).is_err(), "{symbol:?}");
    }
}

#[test]
fn unicode_generic_symbols_accepted() {
    for symbol in ["¤", "€", "¥"] {
        assert_eq!(
            HourlyRateDefaults::new(symbol, 1.0).unwrap().symbol(),
            symbol
        );
    }
}

#[test]
fn zero_and_decimal_rates_accepted() {
    assert_eq!(
        HourlyRateDefaults::new("¤", 0.0).unwrap().rate().amount(),
        0.0
    );
    assert_eq!(
        HourlyRateDefaults::new("¤", 25.5).unwrap().rate().amount(),
        25.5
    );
}

#[test]
fn negative_nan_infinite_rates_rejected() {
    for amount in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(HourlyRateDefaults::new("¤", amount).is_err());
    }
}

#[test]
fn derived_equality_is_trimmed_symbol_and_amount() {
    let canonical = HourlyRateDefaults::default();
    assert_eq!(HourlyRateDefaults::new(" ¤ ", 0.0).unwrap(), canonical);
    assert_ne!(HourlyRateDefaults::new("¤", 1.0).unwrap(), canonical);
}
