use std::sync::atomic::{AtomicBool, Ordering};

static SETTINGS_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) fn spawn() {
    if SETTINGS_RUNNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    if let Err(error) = std::thread::Builder::new()
        .name("babydra-settings".to_string())
        .spawn(|| {
            crate::modules::shell::settings::ui::open();
            SETTINGS_RUNNING.store(false, Ordering::Release);
        })
    {
        tracing::warn!("cannot start settings thread: {error}");
        SETTINGS_RUNNING.store(false, Ordering::Release);
    }
}
