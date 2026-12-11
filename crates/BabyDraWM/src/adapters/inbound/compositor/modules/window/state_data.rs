use super::models::animation::WindowAnimation;
use smithay::desktop::Window;
use smithay::utils::{Logical, Point, Size};
use tracing::warn;

#[derive(Default, Debug, Clone)]
pub(crate) struct WindowStateData {
    pub(crate) saved_location: Option<Point<i32, Logical>>,
    pub(crate) saved_size: Option<Size<i32, Logical>>,
    pub(crate) is_minimized: bool,
    pub(crate) has_opened: bool,
    pub(crate) animation: Option<WindowAnimation>,
}

pub(crate) fn window_state(window: &Window) -> &std::sync::Mutex<WindowStateData> {
    window.user_data().get_or_insert(Default::default)
}

pub(crate) fn lock_window_state(window: &Window) -> std::sync::MutexGuard<'_, WindowStateData> {
    match window_state(window).lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            warn!("recovering poisoned per-window state lock");
            poisoned.into_inner()
        }
    }
}
