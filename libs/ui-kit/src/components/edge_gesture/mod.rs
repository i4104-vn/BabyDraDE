mod draw;
mod layout;
mod state;

pub use draw::{draw_edge_gesture, edge_bulge_path, EdgeGestureStyle};
pub use layout::{
    compute_depth, EdgeGestureShape, EdgeGestureSide, DEFAULT_EDGE_GESTURE_LENGTH,
    DEFAULT_EDGE_GESTURE_MAX_DEPTH,
};
pub use state::EdgeGestureState;
