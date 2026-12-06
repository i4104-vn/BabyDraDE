mod api;
mod transport;

#[cfg(test)]
mod tests;
pub use api::client::ShortcutClient;
pub(crate) use api::error;
pub use api::error::ShortcutError;
#[cfg(test)]
pub(crate) use api::snapshot;
pub use api::snapshot::read_all;
pub use common::{ShortcutBinding, ShortcutManifest, ShortcutTarget};
