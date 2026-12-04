#![allow(unsafe_op_in_unsafe_fn)]
#![allow(clippy::items_after_test_module, clippy::module_inception)]

pub mod protocol;
pub mod shortcuts;

mod app;
mod core;
mod infra;
pub mod modules;
mod shared;

use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    app::run()
}
