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

        // Render across shallow and deep pulls, including the old panic range.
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
    fn gradient_is_strongest_at_the_finger() {
        let mut surface = ImageSurface::create(Format::ARgb32, 100, 1000).expect("surface");
        let context = Context::new(&surface).expect("context");
        let shape = EdgeGestureShape {
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            center: 500.0,
            length: 1000.0,
            depth: 36.0,
            progress: 1.0,
        };
        draw_edge_gesture(&context, &shape, &EdgeGestureStyle::default()).expect("draw");
        drop(context);

        let stride = surface.stride() as usize;
        let data = surface.data().expect("pixels");
        let alpha_at = |x: usize, y: usize| data[y * stride + x * 4 + 3];

        let middle = alpha_at(2, 500);
        let top_corner = alpha_at(2, 10);
        let bottom_corner = alpha_at(2, 990);
        assert!(middle > top_corner, "middle {middle} vs top {top_corner}");
        assert!(
            middle > bottom_corner,
            "middle {middle} vs bottom {bottom_corner}"
        );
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
