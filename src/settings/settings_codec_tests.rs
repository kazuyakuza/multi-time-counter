use crate::domain::SegmentVisibility;
use crate::settings::settings_codec::*;
use crate::time::TimeError;

#[test]
fn segment_codec_round_trips_every_valid_state_and_rejects_both_hidden() {
    let cases = [
        (SegmentVisibility::all_visible(), "hh:mm:ss"),
        (SegmentVisibility::new(false, true).unwrap(), "mm:ss"),
        (SegmentVisibility::new(true, false).unwrap(), "hh:mm"),
    ];
    for (visibility, text) in cases {
        assert_eq!(encode_segment_visibility(visibility), text);
        assert_eq!(decode_segment_visibility(text), Some(visibility));
    }
    for text in [
        "",
        "mm",
        "MM:SS",
        " mm:ss ",
        "hh:mm:ss:ff",
        "unknown",
        "hh:mm:ss\n",
    ] {
        assert_eq!(decode_segment_visibility(text), None, "{text:?}");
    }
    assert_eq!(
        SegmentVisibility::new(false, false),
        Err(TimeError::BothSegmentsHidden)
    );
}

#[test]
fn rate_mode_codec_is_strict() {
    assert_eq!(encode_rate_mode(true), "true");
    assert_eq!(encode_rate_mode(false), "false");
    assert_eq!(decode_rate_mode("true"), Some(true));
    assert_eq!(decode_rate_mode("false"), Some(false));
    for text in ["True", "1", " true", "", "false "] {
        assert_eq!(decode_rate_mode(text), None, "{text:?}");
    }
}

#[test]
fn rate_amount_codec_canonicalizes() {
    assert_eq!(
        encode_rate_amount(crate::domain::HourlyRate::new(25.5).unwrap()),
        "25.5"
    );
    assert_eq!(
        encode_rate_amount(crate::domain::HourlyRate::new(0.0).unwrap()),
        "0"
    );
    assert_eq!(
        decode_rate_amount("25.5").map(|rate| rate.amount()),
        Some(25.5)
    );
    assert_eq!(decode_rate_amount("0").map(|rate| rate.amount()), Some(0.0));
    for text in ["-1", "NaN", "inf", "", "abc"] {
        assert_eq!(decode_rate_amount(text), None, "{text:?}");
    }
}

#[test]
fn logical_keys_are_exact() {
    assert_eq!(TIME_SEGMENT_VISIBILITY_KEY, "time.segment_visibility");
    assert_eq!(LAYOUT_ORIENTATION_KEY, "layout.orientation");
    assert_eq!(EXIT_BEHAVIOR_KEY, "exit.behavior");
    assert_eq!(HOURLY_RATE_MODE_KEY, "hourly_rate.mode");
    assert_eq!(HOURLY_RATE_DEFAULT_SYMBOL_KEY, "hourly_rate.default_symbol");
    assert_eq!(HOURLY_RATE_DEFAULT_RATE_KEY, "hourly_rate.default_rate");
}
