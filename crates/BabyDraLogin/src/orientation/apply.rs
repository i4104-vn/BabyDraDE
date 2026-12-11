use super::{auto, config, outputs};

pub(crate) fn apply() {
    let Some(path) = config::find_config() else {
        tracing::warn!("greeter: no readable display.toml found; keeping default orientation");
        return;
    };
    let display_config = config::load_config(&path);
    match outputs::apply_protocol(&display_config) {
        Ok(applied) => {
            tracing::info!("greeter: applied orientation to {applied} output(s)");
        }
        Err(error) => {
            tracing::warn!("greeter: cannot set orientation over Wayland: {error}");
        }
    }
    auto::start_auto_rotate();
}
