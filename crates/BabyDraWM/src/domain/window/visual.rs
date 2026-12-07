use crate::domain::window::geometry::Rectangle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindowVisualState {
    pub(crate) active: bool,
    pub(crate) scale_factor: f64,
    pub(crate) alpha_factor: f32,
    pub(crate) target_rect: Option<Rectangle<f64>>,
}

impl WindowVisualState {
    pub(crate) fn idle() -> Self {
        Self {
            active: false,
            scale_factor: 1.0,
            alpha_factor: 1.0,
            target_rect: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct WindowMetadata {
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) app_name: String,
}
