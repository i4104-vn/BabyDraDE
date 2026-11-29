
mod entry;
mod error;
mod store;

#[cfg(test)]
mod tests;

pub use error::RegistrationError;
pub use store::ShortcutRegistry;
