use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let result = window_manager::run();
    common::threading::shutdown_all();
    result
}
