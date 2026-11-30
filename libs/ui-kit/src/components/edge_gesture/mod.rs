mod draw;
mod layout;
mod state;

pub use draw::{draw_edge_gesture, edge_bulge_path, EdgeGestureStyle};
pub use layout::{
    compute_depth, EdgeGestureShape, EdgeGestureSide, DEFAULT_EDGE_GESTURE_LENGTH,
    DEFAULT_EDGE_GESTURE_MAX_DEPTH,
};
pub use state::EdgeGestureState;

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{Context, Format, ImageSurface};

    #[test]
    fn draw_edge_gesture_handles_shallow_pulls() {
        let surface = ImageSurface::create(Format::ARgb32, 80, 240).expect("surface");
        let context = Context::new(&surface).expect("context");
        let style = EdgeGestureStyle::default();

        // draw_chevron runs for depth > 10; the old upper bound (depth - 12)
        // was smaller than the lower bound (8) for every depth below 20.
        for depth in [1.5, 10.1, 12.0, 15.0, 19.9, 20.0, 30.0, 57.5] {
            let shape = EdgeGestureShape {
                side: EdgeGestureSide::Left,
                edge_pos: 0.0,
                center: 120.0,
                length: DEFAULT_EDGE_GESTURE_LENGTH,
                depth,
                progress: 0.2,
            };
            assert!(
                draw_edge_gesture(&context, &shape, &style).is_ok(),
                "depth {depth} should render"
            );
        }
    }

    #[test]
    fn bulge_path_has_round_tip_and_flared_tails() {
        let surface = ImageSurface::create(Format::ARgb32, 120, 240).expect("surface");
        let context = Context::new(&surface).expect("context");

        edge_bulge_path(&context, 150.0, 40.0);
        let (x0, y0, x1, y1) = context.path_extents().expect("path extents");

        assert!(x0.abs() < 0.5, "tails start on the edge: {x0}");
        assert!(
            (x1 - 40.0).abs() < 0.5,
            "round tip reaches the pull depth: {x1}"
        );
        assert!(
            (y0 + 75.0).abs() < 0.5,
            "top tail ends at -half length: {y0}"
        );
        assert!(
            (y1 - 75.0).abs() < 0.5,
            "bottom tail ends at +half length: {y1}"
        );
    }
}
