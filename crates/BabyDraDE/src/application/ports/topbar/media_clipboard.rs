use crate::domain::island::ClipboardEntry;

pub trait MediaReadPort: Send + Sync {
    fn media_metadata(&self) -> Option<String>;
    fn media_artwork(&self, url: &str) -> Option<Vec<u8>>;
}

pub trait MediaCommandPort: Send + Sync {
    fn control_media(&self, command: &str);
}

pub trait ClipboardReadPort: Send + Sync {
    fn clipboard_revision(&self) -> u64;
    fn clipboard_enabled(&self) -> bool;
    fn clipboard_history(&self) -> Vec<ClipboardEntry>;
    fn clipboard_max_items(&self) -> usize;
}

pub trait ClipboardCommandPort: Send + Sync {
    fn copy_clipboard(&self, entry: &ClipboardEntry);
}
