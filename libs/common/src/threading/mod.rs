mod registry;
mod stop;
mod worker;
pub use registry::{register, registry, shutdown_all, spawn_registered, WorkerRegistry};
pub use stop::{stop_channel, StopReceiver, StopSender};
pub use worker::{spawn_named, spawn_worker, WorkerHandle};

#[cfg(test)]
mod tests;
