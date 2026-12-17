use super::*;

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
