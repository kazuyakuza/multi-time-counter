use super::*;

#[test]
fn default_orientation_is_vertical() {
    assert_eq!(LayoutOrientation::default(), LayoutOrientation::Vertical);
}

#[test]
fn orientation_codec_is_strict() {
    assert_eq!(
        LayoutOrientation::parse("vertical"),
        Some(LayoutOrientation::Vertical)
    );
    assert_eq!(
        LayoutOrientation::parse("horizontal"),
        Some(LayoutOrientation::Horizontal)
    );
    assert_eq!(LayoutOrientation::Vertical.as_str(), "vertical");
    assert_eq!(LayoutOrientation::Horizontal.as_str(), "horizontal");
    for text in [
        "",
        "Vertical",
        "VERTICAL",
        " vertical",
        "vertical\n",
        "horizontal ",
        "other",
    ] {
        assert_eq!(LayoutOrientation::parse(text), None, "{text:?}");
    }
}
