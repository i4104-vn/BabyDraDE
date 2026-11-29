
mod handler;
mod models;

#[cfg(test)]
mod tests;

pub use handler::scan_home;
pub use models::{FileEntry, MAX_DEPTH, MAX_ENTRIES, SKIP_DIRS};

pub mod index {
    pub use super::{scan_home, FileEntry, MAX_DEPTH, MAX_ENTRIES, SKIP_DIRS};
}
