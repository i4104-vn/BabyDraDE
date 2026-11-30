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
    fn depth_is_zero_when_not_pulled() {
        assert_eq!(compute_depth(0.0, 120.0, 46.0), 0.0);
        assert_eq!(compute_depth(-10.0, 120.0, 46.0), 0.0);
    }

    #[test]
    fn depth_increases_monotonically_with_pull() {
        let d1 = compute_depth(30.0, 120.0, 46.0);
        let d2 = compute_depth(60.0, 120.0, 46.0);
        let d3 = compute_depth(120.0, 120.0, 46.0);
        assert!(d1 > 0.0);
        assert!(d2 > d1);
        assert!(d3 > d2);
    }

    #[test]
    fn bounding_box_covers_bulge_area() {
        let shape = EdgeGestureShape {
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            center: 400.0,
            length: 150.0,
            depth: 40.0,
            progress: 0.8,
        };
        let (x, y, w, h) = shape.bounding_box();
        assert!(x <= 0.0);
        assert!(x + w >= 40.0);
        assert!(y <= 400.0 - 75.0);
        assert!(y + h >= 400.0 + 75.0);
    }

    #[test]
    fn overlay_region_clamps_to_screen() {
        let shape = EdgeGestureShape {
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            center: 400.0,
            length: 150.0,
            depth: 40.0,
            progress: 0.8,
        };
        let region = shape.overlay_region((1.0, 1.0), 1920, 1080);
        assert_eq!(region.0, 0);
        assert!(region.2 > 0);
        assert!(region.3 > 0);
    }

    #[test]
    fn state_tracks_pull_distance_and_trigger() {
        let mut state = EdgeGestureState::new();
        state.start(EdgeGestureSide::Left, 0.0, (10.0, 300.0), 100.0);
        assert!(state.is_active());
        assert_eq!(state.pull_distance(), 0.0);
        assert!(!state.is_triggered());

        state.update((60.0, 310.0));
        assert_eq!(state.pull_distance(), 50.0);
        assert_eq!(state.progress(), 0.5);
        assert!(!state.is_triggered());

        state.update((120.0, 310.0));
        assert_eq!(state.pull_distance(), 110.0);
        assert!(state.progress() > 1.0);
        assert!(state.is_triggered());

        let shape = state.shape().expect("shape should exist");
        assert_eq!(shape.side, EdgeGestureSide::Left);
        assert_eq!(shape.center, 310.0);
        assert!(shape.depth > 0.0);

        state.finish();
        assert!(!state.is_active());
        assert!(state.shape().is_none());
    }

    #[test]
    fn cairo_renders_without_errors() {
        let surface = ImageSurface::create(Format::ARgb32, 200, 300).expect("surface");
        let context = Context::new(&surface).expect("context");

        let shape = EdgeGestureShape {
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            center: 150.0,
            length: 150.0,
            depth: 40.0,
            progress: 1.0,
        };
        let style = EdgeGestureStyle::default();
        let res = draw_edge_gesture(&context, &shape, &style);
        assert!(res.is_ok());
    }
}
