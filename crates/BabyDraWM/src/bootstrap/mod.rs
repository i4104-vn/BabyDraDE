mod autostart;
mod cli;
mod container;
mod env;
mod runtime;

use std::error::Error;

pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    env::init_tracing();
    if cli::dispatch() {
        return Ok(());
    }
    env::ensure_runtime_dir();
    let state = container::build_state()?;
    runtime::run_loop(state)
}
