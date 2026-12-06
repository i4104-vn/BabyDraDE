#![allow(unsafe_op_in_unsafe_fn)]
#![allow(clippy::items_after_test_module, clippy::module_inception)]

mod app;
mod core;
mod infra;
mod modules;
pub mod protocol;
mod shared;
pub mod shortcuts;
use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    app::run()
}
