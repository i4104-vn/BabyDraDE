use super::{edge_at, is_inside_frame, is_inside_titlebar};
use common::BORDER_MARGIN;
use smithay::{
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
    utils::{Logical, Point},
};

fn pt(x: f64, y: f64) -> Point<f64, Logical> {
    (x, y).into()
}

#[test]
fn edge_at_detects_bands_inside_the_frame() {
    assert_eq!(
        edge_at(pt(104.0, 300.0), 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::Left)
    );
    assert_eq!(
        edge_at(pt(496.0, 300.0), 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::Right)
    );
    assert_eq!(
        edge_at(pt(300.0, 104.0), 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::Top)
    );
    assert_eq!(
        edge_at(pt(300.0, 396.0), 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::Bottom)
    );
    assert_eq!(
        edge_at(pt(104.0, 104.0), 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::TopLeft)
    );
}

#[test]
fn edge_at_detects_bands_in_the_margin_outside_the_frame() {
    let outside_left = pt(100.0 - BORDER_MARGIN + 1.0, 300.0);
    assert_eq!(
        edge_at(outside_left, 100.0, 100.0, 400.0, 300.0),
        Some(ResizeEdge::Left)
    );
    assert!(!is_inside_frame(outside_left, 100.0, 100.0, 400.0, 300.0));
}

#[test]
fn edge_at_rejects_interior_and_points_beyond_the_margin() {
    assert_eq!(edge_at(pt(300.0, 250.0), 100.0, 100.0, 400.0, 300.0), None);
    assert_eq!(
        edge_at(
            pt(100.0 - BORDER_MARGIN - 1.0, 300.0),
            100.0,
            100.0,
            400.0,
            300.0
        ),
        None
    );
    assert_eq!(
        edge_at(
            pt(300.0, 100.0 + 300.0 + BORDER_MARGIN + 1.0),
            100.0,
            100.0,
            400.0,
            300.0
        ),
        None
    );
}

#[test]
fn titlebar_area_takes_precedence_over_resize_edges() {
    assert!(is_inside_titlebar(
        pt(104.0, 104.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
    assert!(is_inside_titlebar(
        pt(496.0, 110.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
    assert!(is_inside_titlebar(
        pt(300.0, 101.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
    assert!(!is_inside_titlebar(
        pt(300.0, 134.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
    assert!(!is_inside_titlebar(
        pt(99.0, 110.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
    assert!(!is_inside_titlebar(
        pt(300.0, 99.0),
        100.0,
        100.0,
        400.0,
        134.0
    ));
}

#[test]
fn is_inside_frame_includes_the_frame_boundary() {
    assert!(is_inside_frame(
        pt(100.0, 100.0),
        100.0,
        100.0,
        400.0,
        300.0
    ));
    assert!(is_inside_frame(
        pt(500.0, 400.0),
        100.0,
        100.0,
        400.0,
        300.0
    ));
    assert!(!is_inside_frame(
        pt(99.0, 250.0),
        100.0,
        100.0,
        400.0,
        300.0
    ));
    assert!(!is_inside_frame(
        pt(300.0, 401.0),
        100.0,
        100.0,
        400.0,
        300.0
    ));
}
