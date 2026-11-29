
use std::path::PathBuf;

pub const MAX_ENTRIES: usize = 400;
pub const MAX_DEPTH: usize = 3;
pub const SKIP_DIRS: &[&str] = &[
    ".cache",
    ".config",
    ".local",
    ".git",
    ".cargo",
    ".rustup",
    ".npm",
    ".pnpm-store",
    "node_modules",
    "target",
    "Library",
    ".steam",
    ".wine",
    ".dbus",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub lower: String,
    pub path: PathBuf,
    pub is_dir: bool,
}
