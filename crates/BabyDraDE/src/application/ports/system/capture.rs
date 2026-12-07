use std::path::Path;
use std::path::PathBuf;

pub trait CapturePort: Send + Sync {
    fn capture(&self, output: Option<&str>, index: u32) -> Option<PathBuf>;
    fn remove(&self, path: &Path);
}
