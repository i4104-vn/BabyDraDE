use crate::adapters::inbound::compositor::app::{self, wiring};
use std::error::Error;

pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    app::bootstrap::init_tracing();
    if app::bootstrap::commands::dispatch() {
        return Ok(());
    }
    app::bootstrap::ensure_runtime_dir();
    let state = wiring::build_state()?;
    app::runtime::run_loop(state)
}
