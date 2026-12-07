use crate::domain::island::ClipboardEntry;
use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

use common::constants::island::{
    CLIPBOARD_REVISION_HASH_OFFSET, CLIPBOARD_REVISION_HASH_PRIME, CLIPBOARD_REVISION_TTL,
};
use services::system::clipboard as system_clipboard;

thread_local! {
    static REVISION_CACHE: RefCell<Option<(Instant, u64)>> = const { RefCell::new(None) };
}

fn map_entry(entry: system_clipboard::ClipboardEntry) -> ClipboardEntry {
    ClipboardEntry {
        mime: entry.mime,
        data: entry.data,
        preview: entry.preview,
        timestamp: entry.timestamp,
    }
}

pub fn history() -> Vec<ClipboardEntry> {
    system_clipboard::history()
        .into_iter()
        .map(map_entry)
        .collect()
}

fn compute_revision() -> u64 {
    let mut hash = CLIPBOARD_REVISION_HASH_OFFSET;
    for entry in system_clipboard::history() {
        for byte in entry.preview.as_bytes() {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(CLIPBOARD_REVISION_HASH_PRIME);
        }
        hash = (hash ^ entry.timestamp).wrapping_mul(CLIPBOARD_REVISION_HASH_PRIME);
    }
    hash
}

pub fn revision() -> u64 {
    REVISION_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((checked_at, value)) = *cache {
            if checked_at.elapsed() < CLIPBOARD_REVISION_TTL {
                return value;
            }
        }
        let value = compute_revision();
        *cache = Some((Instant::now(), value));
        value
    })
}

pub fn invalidate_revision() {
    REVISION_CACHE.with(|cache| {
        *cache.borrow_mut() = None;
    });
}

pub fn copy_to_system(entry: &ClipboardEntry) {
    if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&entry.data);
        }
    }
    system_clipboard::store_selection(&entry.mime, &[], &entry.data);
    invalidate_revision();
}
