use gtk4::PositionType;

use super::*;

fn bounds() -> ScreenRect {
    ScreenRect::new(0, 0, 1920, 1080)
}

/// Pure simulation: fit -> native placement -> offset -> final rect.
fn placed_rect(
    anchor: ScreenRect,
    preferred: PositionType,
    size: (i32, i32),
    policy: FitPolicy,
    cross: CrossAlign,
) -> (PositionType, ScreenRect, ScreenRect, (i32, i32)) {
    let (position, rect) = fit_rect_with_policy(
        anchor,
        preferred,
        size,
        bounds(),
        EDGE_MARGIN,
        ANCHOR_GAP,
        cross,
        policy,
    );
    // The caller caps the popover content to the fitted size, so simulate
    // GTK's native placement with that size rather than the raw request.
    let native = native_rect_for(anchor, position, (rect.width, rect.height));
    let offset = offset_for_rect(native, rect);
    let mut placed = native;
    placed.x += offset.0;
    placed.y += offset.1;
    (position, rect, placed, offset)
}

#[test]
fn clamp_shifts_left_overflow_right() {
    let rect = ScreenRect::new(-60, 20, 200, 300);
    let clamped = clamp_to_bounds(rect, bounds(), EDGE_MARGIN);
    assert_eq!(clamped.x, EDGE_MARGIN);
    assert_eq!(clamped.right(), EDGE_MARGIN + 200);
    assert_eq!(clamped.y, 20);
}

#[test]
fn clamp_shifts_right_overflow_left_and_shrinks() {
    let rect = ScreenRect::new(1800, 20, 240, 300);
    let clamped = clamp_to_bounds(rect, bounds(), EDGE_MARGIN);
    assert_eq!(clamped.right(), 1920 - EDGE_MARGIN);
    assert_eq!(clamped.width, 240);

    let too_wide = ScreenRect::new(0, 0, 4000, 4000);
    let capped = clamp_to_bounds(too_wide, bounds(), 8);
    assert_eq!(capped.width, 1920 - 16);
    assert_eq!(capped.height, 1080 - 16);
    assert_eq!(capped.x, 8);
    assert_eq!(capped.y, 8);
}

#[test]
fn flip_position_is_symmetric() {
    assert_eq!(flip_position(PositionType::Bottom), PositionType::Top);
    assert_eq!(flip_position(PositionType::Top), PositionType::Bottom);
    assert_eq!(flip_position(PositionType::Right), PositionType::Left);
    assert_eq!(flip_position(PositionType::Left), PositionType::Right);
}

#[test]
fn bottom_menu_near_left_edge_is_shifted_inward() {
    // Anchor hugging the left monitor edge, like the panel logo.
    let anchor = ScreenRect::new(0, 8, 24, 28);
    let (position, rect) = fit_rect(
        anchor,
        PositionType::Bottom,
        (200, 320),
        bounds(),
        EDGE_MARGIN,
        ANCHOR_GAP,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Bottom);
    assert_eq!(rect.x, EDGE_MARGIN);
    assert_eq!(rect.y, anchor.bottom() + ANCHOR_GAP);
    assert!(rect.right() <= 1920 - EDGE_MARGIN);
    assert!(rect.bottom() <= 1080 - EDGE_MARGIN);
}

#[test]
fn native_bottom_placement_is_centered_and_flush() {
    // GTK uses the parent widget's bounds as the pointing rect; with its
    // default alignment the popup is centered and touches the bottom edge.
    let anchor = ScreenRect::new(100, 8, 24, 28);
    let native = native_rect_for(anchor, PositionType::Bottom, (200, 100));
    assert_eq!(native, ScreenRect::new(12, anchor.bottom(), 200, 100));
}

#[test]
fn native_side_placement_is_centered_on_cross_axis() {
    let anchor = ScreenRect::new(1890, 120, 20, 28);
    let right = native_rect_for(anchor, PositionType::Right, (240, 100));
    assert_eq!(right, ScreenRect::new(anchor.right(), 84, 240, 100));
    let left = native_rect_for(anchor, PositionType::Left, (240, 100));
    assert_eq!(left, ScreenRect::new(anchor.x - 240, 84, 240, 100));
}

#[test]
fn popup_near_bottom_flips_to_top_without_touching_anchor() {
    let anchor = ScreenRect::new(960, 1060, 24, 28);
    let (position, _rect, placed, _offset) = placed_rect(
        anchor,
        PositionType::Bottom,
        (200, 300),
        FitPolicy::Flip,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Top);
    assert_eq!(placed.bottom(), anchor.y - ANCHOR_GAP);
    assert!(placed.y >= EDGE_MARGIN);
    assert!(!placed.intersects(&anchor));
}

#[test]
fn popup_near_right_flips_to_left_without_touching_anchor() {
    let anchor = ScreenRect::new(1890, 120, 20, 28);
    let (position, _rect, placed, _offset) = placed_rect(
        anchor,
        PositionType::Right,
        (240, 100),
        FitPolicy::Flip,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Left);
    assert_eq!(placed.right(), anchor.x - ANCHOR_GAP);
    assert!(placed.x >= EDGE_MARGIN);
    assert!(!placed.intersects(&anchor));
}

#[test]
fn end_cross_alignment_keeps_trailing_edges_together() {
    let anchor = ScreenRect::new(1890, 120, 20, 28);
    let rect = rect_for_position(
        anchor,
        PositionType::Left,
        (240, 100),
        ANCHOR_GAP,
        CrossAlign::End,
    );
    assert_eq!(rect.right(), anchor.x - ANCHOR_GAP);
    assert_eq!(rect.bottom(), anchor.bottom());

    let (position, fitted) = fit_rect(
        anchor,
        PositionType::Right,
        (240, 100),
        bounds(),
        EDGE_MARGIN,
        ANCHOR_GAP,
        CrossAlign::End,
    );
    assert_eq!(position, PositionType::Left);
    assert_eq!(fitted.bottom(), anchor.bottom());
    assert!(fitted.x >= EDGE_MARGIN);
}

#[test]
fn small_bounds_still_produce_non_negative_rectangles() {
    let tiny = ScreenRect::new(0, 0, 4, 4);
    let clamped = clamp_to_bounds(ScreenRect::new(-50, -50, 200, 200), tiny, 8);
    assert_eq!(clamped.x, 8);
    assert_eq!(clamped.y, 8);
    assert_eq!(clamped.width, 0);
    assert_eq!(clamped.height, 0);
}

#[test]
fn intersects_uses_half_open_intervals() {
    let a = ScreenRect::new(0, 0, 10, 10);
    let b = ScreenRect::new(10, 0, 10, 10);
    assert!(!a.intersects(&b));
    assert!(a.intersects(&ScreenRect::new(9, 9, 5, 5)));
}

#[test]
fn offset_roundtrip_matches_fitted_rect_for_every_side_and_cross() {
    let anchor = ScreenRect::new(900, 400, 24, 28);
    let size = (240, 200);
    for position in [
        PositionType::Bottom,
        PositionType::Top,
        PositionType::Left,
        PositionType::Right,
    ] {
        for cross in [CrossAlign::Start, CrossAlign::End] {
            let (_position, rect, placed, offset) =
                placed_rect(anchor, position, size, FitPolicy::Flip, cross);
            let native = native_rect_for(anchor, position, size);
            assert_eq!(
                offset,
                offset_for_rect(native, rect),
                "{position:?} / {cross:?}"
            );
            assert_eq!(placed, rect, "{position:?} / {cross:?}");
            assert!(!placed.intersects(&anchor), "{position:?} / {cross:?}");
        }
    }
}

#[test]
fn bottom_offset_keeps_gap_without_covering_anchor() {
    // Regression: the old fitter rebuilt a pointing rect from
    // widget_origin() and the popup jumped to the window's top-left. The
    // gap now comes from the y offset on top of GTK's flush placement.
    let anchor = ScreenRect::new(1500, 8, 24, 28);
    let (position, rect, placed, offset) = placed_rect(
        anchor,
        PositionType::Bottom,
        (240, 200),
        FitPolicy::KeepSide,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Bottom);
    assert_eq!(offset.1, ANCHOR_GAP);
    assert_eq!(rect, placed);
    assert_eq!(placed.y, anchor.bottom() + ANCHOR_GAP);
    assert!(placed.y >= anchor.bottom() + 10);
    assert!(!placed.intersects(&anchor));
}

#[test]
fn pointer_point_offset_keeps_callers_pointing_rect() {
    // Callers set a 1x1 pointing rect themselves. GTK centers the popup on
    // it natively; only the offset moves it to the fitted rectangle.
    let point = ScreenRect::new(400, 300, 1, 1);
    let native = native_rect_for(point, PositionType::Bottom, (200, 100));
    assert_eq!(native, ScreenRect::new(300, 301, 200, 100));
    let target = ScreenRect::new(400, 313, 200, 100);
    assert_eq!(offset_for_rect(native, target), (100, 12));
}

#[test]
fn topbar_tooltip_stays_below_anchor_with_minimum_gap() {
    const {
        assert!(ANCHOR_GAP >= 10 && ANCHOR_GAP <= 16);
    }
    let anchor = ScreenRect::new(1500, 6, 28, 28);
    let (position, rect, placed, offset) = placed_rect(
        anchor,
        PositionType::Bottom,
        (260, 300),
        FitPolicy::KeepSide,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Bottom);
    assert_eq!(rect, placed);
    assert_eq!(offset.1, ANCHOR_GAP);
    assert!(rect.y >= anchor.bottom() + ANCHOR_GAP);
    assert!(rect.y >= anchor.bottom() + 10);
    assert!(!rect.intersects(&anchor));
    assert!(rect.right() <= bounds().right() - EDGE_MARGIN);
    assert!(rect.bottom() <= bounds().bottom() - EDGE_MARGIN);
}

#[test]
fn topbar_tooltip_near_right_edge_clamps_instead_of_flipping() {
    let anchor = ScreenRect::new(1896, 8, 20, 28);
    let (position, rect, placed, offset) = placed_rect(
        anchor,
        PositionType::Bottom,
        (260, 300),
        FitPolicy::KeepSide,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Bottom);
    assert_eq!(rect, placed);
    // The right-edge correction is a purely horizontal shift.
    assert!(offset.0 < 0);
    assert_eq!(offset.1, ANCHOR_GAP);
    assert_eq!(placed.right(), bounds().right() - EDGE_MARGIN);
    assert!(rect.y >= anchor.bottom() + 10);
    assert!(!rect.intersects(&anchor));
}

#[test]
fn keep_side_shrinks_near_bottom_without_covering_anchor() {
    let anchor = ScreenRect::new(960, 1000, 24, 28);
    let (position, rect, placed, offset) = placed_rect(
        anchor,
        PositionType::Bottom,
        (200, 300),
        FitPolicy::KeepSide,
        CrossAlign::Start,
    );
    assert_eq!(position, PositionType::Bottom);
    assert_eq!(rect, placed);
    assert_eq!(offset.1, ANCHOR_GAP);
    assert_eq!(rect.y, anchor.bottom() + ANCHOR_GAP);
    assert!(rect.height < 300);
    assert_eq!(rect.bottom(), bounds().bottom() - EDGE_MARGIN);
    assert!(!rect.intersects(&anchor));
}

#[test]
fn end_aligned_side_popover_never_covers_its_button() {
    // Audio-device button on the right edge of the panel: the fitter flips
    // it to the left and End alignment keeps its bottom on the button.
    let anchor = ScreenRect::new(1896, 700, 24, 28);
    let (position, rect, placed, _offset) = placed_rect(
        anchor,
        PositionType::Right,
        (240, 180),
        FitPolicy::Flip,
        CrossAlign::End,
    );
    assert_eq!(position, PositionType::Left);
    assert_eq!(rect, placed);
    assert_eq!(rect.right(), anchor.x - ANCHOR_GAP);
    assert_eq!(rect.bottom(), anchor.bottom());
    assert!(!rect.intersects(&anchor));
}
