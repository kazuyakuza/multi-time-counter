use super::*;

#[test]
fn empty_content_floors_at_minimum() {
    assert_eq!(content_size(0, 0, None), (560.0, 320.0));
}

#[test]
fn single_card_exactly_meets_the_height_floor() {
    assert_eq!(content_size(1, 0, None), (560.0, 320.0));
}

#[test]
fn two_cards_exceed_the_height_floor() {
    assert_eq!(content_size(2, 0, None), (560.0, 508.0));
}

#[test]
fn larger_tab_drives_the_estimate() {
    assert_eq!(content_size(1, 3, None), (560.0, 696.0));
    assert_eq!(content_size(2, 5, None), (560.0, 1072.0));
    assert_eq!(content_size(2, 5, None), content_size(5, 0, None));
    assert_eq!(content_size(5, 2, None), content_size(5, 0, None));
}

#[test]
fn width_is_independent_of_counts() {
    assert_eq!(content_size(0, 0, None).0, 560.0);
    assert_eq!(content_size(50, 80, None).0, 560.0);
}

#[test]
fn long_list_is_capped_by_the_screen() {
    assert_eq!(content_size(100, 0, Some((800.0, 900.0))), (560.0, 900.0));
}

#[test]
fn tiny_screen_wins_over_the_floor() {
    assert_eq!(content_size(0, 0, Some((400.0, 300.0))), (400.0, 300.0));
}

#[test]
fn no_screen_applies_no_cap() {
    assert_eq!(content_size(100, 0, None).1, 18932.0);
}
