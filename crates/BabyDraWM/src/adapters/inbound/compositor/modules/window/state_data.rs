pub(crate) use crate::adapters::inbound::compositor::modules::window::models::state::WindowStateData;
use smithay::desktop::Window;
use tracing::warn;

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
