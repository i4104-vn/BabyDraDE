use std::io::Write;
use std::process::{Command, Stdio};

pub(super) fn entries() -> Vec<services::system::clipboard::ClipboardEntry> {
    services::system::clipboard::history()
}

pub(super) fn copy_to_system_clipboard(entry: &services::system::clipboard::ClipboardEntry) {
    if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&entry.data);
        }
    }
    services::system::clipboard::store_selection(&entry.mime, &[], &entry.data);
}
