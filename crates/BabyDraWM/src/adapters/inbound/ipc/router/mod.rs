mod delivery;
mod lifecycle;
mod routing;
mod state;
pub use state::Router;

#[cfg(test)]
pub(crate) use state::PEERS_TOPIC;
