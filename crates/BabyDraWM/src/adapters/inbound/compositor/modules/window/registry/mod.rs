pub(crate) use crate::adapters::inbound::compositor::modules::window::models::registry::WindowRegistry;
pub(crate) mod cursor_impl;
pub(crate) mod protocol;
pub(crate) use protocol::{cursor, metadata};

#[cfg(test)]
mod tests;
