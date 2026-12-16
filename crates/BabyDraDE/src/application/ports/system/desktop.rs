use crate::domain::desktop::DesktopEntry;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub trait DesktopPort: Send + Sync {
    fn entries(&self) -> Vec<DesktopEntry>;
    fn positions(&self) -> HashMap<String, (i32, i32)>;
    fn cleanup_stale(&self, names: &[String]);
    fn clear_positions(&self);
    fn create_folder(&self);
    fn create_document(&self);
    fn open_terminal(&self, directory: &Path) -> bool;
    fn open_terminal_on_desktop(&self);
    fn open_target(&self, path: &Path);
    fn move_to_trash(&self, path: &Path);
    fn wallpaper_path(&self) -> Option<PathBuf>;
    fn lock_wallpaper_path(&self) -> Option<PathBuf> {
        self.wallpaper_path()
    }
    fn wallpaper_bytes(&self, path: Option<&Path>) -> Vec<u8>;
    fn set_wallpaper(&self, path: &Path) -> Result<(), std::io::Error>;
    fn avatar_path(&self) -> Option<PathBuf>;
}
