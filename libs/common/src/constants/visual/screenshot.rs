use std::time::Duration;

pub const TOOLBAR_SLIDE_DISTANCE: i32 = 35;
pub const TOOLBAR_ENTER_DURATION: Duration = Duration::from_millis(180);
pub const TOOLBAR_EXIT_DURATION: Duration = Duration::from_millis(160);

pub const STROKE_WIDTHS: [f64; 3] = [3.0, 5.5, 9.0];
pub const MIN_SHAPE_SIZE: f64 = 5.0;
pub const MIN_LINE_LENGTH: f64 = 8.0;
pub const STROKE_PADDING: f64 = 8.0;
pub const SHAPE_HIT_PAD: f64 = 4.0;
pub const SEGMENT_HIT_PAD: f64 = 6.0;
pub const STROKE_POINT_SPACING_SQUARED: f64 = 9.0;
pub const ELLIPSE_SEGMENTS: usize = 72;
pub const MOSAIC_TARGET: f64 = 10.0;
