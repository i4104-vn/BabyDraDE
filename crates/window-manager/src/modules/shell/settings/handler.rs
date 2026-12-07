use std::sync::atomic::{AtomicBool, Ordering};

static SETTINGS_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) fn spawn() {
    if SETTINGS_RUNNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            tracing::warn!("cannot locate compositor binary for settings: {error}");
            SETTINGS_RUNNING.store(false, Ordering::Release);
            return;
        }
    };

    match std::process::Command::new(exe).arg("--settings").spawn() {
        Ok(mut child) => {
            if let Err(error) = common::threading::spawn_named("babydra-settings-wait", move || {
                let _ = child.wait();
                SETTINGS_RUNNING.store(false, Ordering::Release);
            }) {
                tracing::warn!("cannot wait for settings process: {error}");
                SETTINGS_RUNNING.store(false, Ordering::Release);
            }
        }
        Err(error) => {
            tracing::warn!("cannot start settings process: {error}");
            SETTINGS_RUNNING.store(false, Ordering::Release);
        }
    }
}
