mod adapters;
mod application;
mod bootstrap;
mod domain;

use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    let result = bootstrap::run();
    common::threading::shutdown_all();
    result
}
