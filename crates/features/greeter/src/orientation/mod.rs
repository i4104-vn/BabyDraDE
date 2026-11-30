use std::time::Duration;

mod auto;
mod config;
mod outputs;

#[cfg(test)]
mod tests;

pub(super) const PROTOCOL_TIMEOUT: Duration = Duration::from_secs(2);

/// Applies configured monitor transforms and starts background auto-rotation.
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
