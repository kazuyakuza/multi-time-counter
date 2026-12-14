use super::*;

fn counts(active: usize, stopped: usize) -> TimerCounts {
    TimerCounts { active, stopped }
}

fn vertical(screen: Option<(f32, f32)>) -> SizeConstraints {
    SizeConstraints {
        orientation: WindowOrientation::Vertical,
        screen,
    }
}

fn horizontal(screen: Option<(f32, f32)>) -> SizeConstraints {
    SizeConstraints {
        orientation: WindowOrientation::Horizontal,
        screen,
    }
}

#[test]
fn vertical_fit_matches_frozen_regressions() {
    assert_eq!(
        constrain_size(vertical_content_size(counts(0, 0)), vertical(None)),
        (560.0, 320.0)
    );
    assert_eq!(
        constrain_size(vertical_content_size(counts(1, 0)), vertical(None)),
        (560.0, 392.0)
    );
    assert_eq!(
        constrain_size(vertical_content_size(counts(2, 0)), vertical(None)),
        (560.0, 612.0)
    );
    assert_eq!(
        constrain_size(vertical_content_size(counts(5, 0)), vertical(None)),
        (560.0, 1272.0)
    );
}

#[test]
fn vertical_100_cards_uncapped_without_monitor() {
    assert_eq!(
        constrain_size(vertical_content_size(counts(100, 0)), vertical(None)),
        (560.0, 22172.0)
    );
}

#[test]
fn vertical_long_list_capped_by_screen() {
    let wide = vertical(Some((800.0, 900.0)));
    assert_eq!(
        constrain_size(vertical_content_size(counts(100, 0)), wide),
        (560.0, 900.0)
    );
    let tiny = vertical(Some((400.0, 300.0)));
    assert_eq!(
        constrain_size(vertical_content_size(counts(0, 0)), tiny),
        (400.0, 300.0)
    );
}

#[test]
fn horizontal_fit_matches_frozen_regressions() {
    let constraint = horizontal(None);
    assert_eq!(
        constrain_size(horizontal_content_size(counts(0, 0)), constraint),
        (560.0, 392.0)
    );
    assert_eq!(
        constrain_size(horizontal_content_size(counts(1, 0)), constraint),
        (560.0, 392.0)
    );
    assert_eq!(
        constrain_size(horizontal_content_size(counts(2, 0)), constraint),
        (1092.0, 392.0)
    );
    assert_eq!(
        constrain_size(horizontal_content_size(counts(3, 0)), constraint),
        (1624.0, 392.0)
    );
    assert_eq!(
        constrain_size(horizontal_content_size(counts(100, 0)), constraint),
        (53228.0, 392.0)
    );
}

#[test]
fn horizontal_row_capped_by_screen() {
    let wide = horizontal(Some((800.0, 900.0)));
    assert_eq!(
        constrain_size(horizontal_content_size(counts(100, 0)), wide),
        (800.0, 392.0)
    );
    let tiny = horizontal(Some((400.0, 300.0)));
    assert_eq!(
        constrain_size(horizontal_content_size(counts(0, 0)), tiny),
        (400.0, 300.0)
    );
}

#[test]
fn larger_list_drives_both_orientations() {
    assert_eq!(
        vertical_content_size(counts(1, 3)),
        vertical_content_size(counts(3, 1))
    );
    assert_eq!(
        vertical_content_size(counts(5, 2)),
        vertical_content_size(counts(2, 5))
    );
    assert_eq!(
        horizontal_content_size(counts(1, 3)),
        horizontal_content_size(counts(3, 1))
    );
    assert_eq!(
        horizontal_content_size(counts(5, 2)),
        horizontal_content_size(counts(2, 5))
    );
    for count in 1..=3 {
        assert_eq!(horizontal_content_size(counts(count, 0)).1, 392.0);
    }
}

#[test]
fn launch_prefers_restored_size_over_content() {
    let input = LaunchInput {
        restored_inner_size: Some((700.0, 500.0)),
        counts: counts(10, 10),
    };
    assert_eq!(launch_size(input), (700.0, 500.0));
}

#[test]
fn launch_without_restored_size_uses_vertical_fallback() {
    let input = LaunchInput {
        restored_inner_size: None,
        counts: counts(0, 0),
    };
    assert_eq!(launch_size(input), (560.0, 320.0));
}

#[test]
fn launch_floors_the_restored_size() {
    let input = LaunchInput {
        restored_inner_size: Some((500.0, 300.0)),
        counts: counts(0, 0),
    };
    assert_eq!(launch_size(input), (520.0, 320.0));
}

#[test]
fn restore_and_fallback_are_capped_by_monitor() {
    let monitor = vertical(Some((1920.0, 1080.0)));
    assert_eq!(constrain_size((2000.0, 1200.0), monitor), (1920.0, 1080.0));
    assert_eq!(
        constrain_size(vertical_content_size(counts(100, 0)), monitor),
        (560.0, 1080.0)
    );
}

#[test]
fn cap_wins_over_floor_and_over_minimum() {
    let tiny = vertical(Some((400.0, 300.0)));
    assert_eq!(constrain_size((500.0, 300.0), tiny), (400.0, 300.0));
    assert_eq!(minimum_size(tiny), (400.0, 300.0));
}

#[test]
fn restored_size_without_monitor_is_not_capped() {
    assert_eq!(
        constrain_size((2000.0, 1200.0), vertical(None)),
        (2000.0, 1200.0)
    );
}

#[test]
fn vertical_minimum_combines_guard_and_floor() {
    assert_eq!(minimum_size(vertical(None)), (520.0, 320.0));
    assert_eq!(
        constrain_size((300.0, 300.0), vertical(None)),
        (520.0, 320.0)
    );
}

#[test]
fn horizontal_minimum_keeps_general_floor() {
    assert_eq!(minimum_size(horizontal(None)), (480.0, 320.0));
    assert_eq!(
        style::HORIZONTAL_MIN_WINDOW_HEIGHT,
        style::CARD_HEIGHT_ESTIMATE
    );
}
