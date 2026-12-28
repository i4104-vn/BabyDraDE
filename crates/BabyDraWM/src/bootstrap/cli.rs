use super::{container, env, runtime};
use crate::adapters::inbound::tools::{filedialog, screenshot, settings};
use std::error::Error;

pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    env::init_tracing();
    if dispatch() {
        return Ok(());
    }
    env::ensure_runtime_dir();
    let state = container::build_state()?;
    runtime::run_loop(state)
}

pub(crate) fn dispatch() -> bool {
    let args: Vec<String> = std::env::args().collect();

    if filedialog::dispatch(&args) {
        return true;
    }

    if args.len() >= 2 && args[1] == "--settings" {
        settings::open(crate::adapters::outbound::system::system_ports());
        return true;
    }

    if args.len() >= 3 && args[1] == "--screenshot-editor" {
        let raw = if args.len() >= 6 {
            match (args[4].parse::<i32>(), args[5].parse::<i32>()) {
                (Ok(width), Ok(height)) if width > 0 && height > 0 => {
                    Some((args[3].clone(), width, height))
                }
                _ => None,
            }
        } else {
            None
        };
        screenshot::open_editor(args[2].clone(), raw);
        return true;
    }
    false
}
