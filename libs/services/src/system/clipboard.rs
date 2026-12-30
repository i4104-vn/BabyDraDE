use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const PREVIEW_CHAR_LIMIT: usize = 240;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ClipboardEntry {
    pub mime: String,
    pub data: Vec<u8>,
    pub preview: String,
    pub timestamp: u64,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
struct CurrentSelection {
    mime: String,
    mime_types: Vec<String>,
}

fn clipboard_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("babydra")
        .join("clipboard")
}

fn current_data_path() -> PathBuf {
    clipboard_dir().join("current.bin")
}

fn current_meta_path() -> PathBuf {
    clipboard_dir().join("current.json")
}

fn history_path() -> PathBuf {
    clipboard_dir().join("history.json")
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn ensure_dir() {
    let _ = fs::create_dir_all(clipboard_dir());
}

fn preview_for(mime: &str, data: &[u8]) -> String {
    if common::constants::is_text_mime(mime) {
        String::from_utf8_lossy(data)
            .chars()
            .take(PREVIEW_CHAR_LIMIT)
            .collect()
    } else {
        format!("<{} bytes>", data.len())
    }
}

pub fn store_selection(mime: &str, mime_types: &[String], data: &[u8]) {
    ensure_dir();

    let _ = fs::write(current_data_path(), data);
    let meta = CurrentSelection {
        mime: mime.to_string(),
        mime_types: mime_types.to_vec(),
    };
    if let Ok(json) = serde_json::to_string(&meta) {
        let _ = fs::write(current_meta_path(), json);
    }

    let config = crate::config::load_clipboard_config();
    if !config.enabled || data.is_empty() {
        return;
    }

    let preview = preview_for(mime, data);
    if preview.is_empty() {
        return;
    }

    let mut entries = history();
    if entries.first().map(|e| e.preview.as_str()) != Some(preview.as_str()) {
        entries.insert(
            0,
            ClipboardEntry {
                mime: mime.to_string(),
                data: data.to_vec(),
                preview,
                timestamp: now_millis(),
            },
        );
        let max_items = config.max_items.max(1);
        entries.truncate(max_items);
        if let Ok(json) = serde_json::to_string(&entries) {
            let _ = fs::write(history_path(), json);
        }
    }
}

pub fn read_current() -> Option<(String, Vec<u8>)> {
    let meta: CurrentSelection =
        serde_json::from_str(&fs::read_to_string(current_meta_path()).ok()?).ok()?;
    let data = fs::read(current_data_path()).ok()?;
    Some((meta.mime, data))
}

pub fn read_current_for(mime_type: &str) -> Option<Vec<u8>> {
    let (mime, data) = read_current()?;
    let cached_text = common::constants::is_text_mime(&mime);
    let request_text = common::constants::is_text_mime(mime_type);
    if mime == mime_type || (cached_text && request_text) {
        Some(data)
    } else {
        None
    }
}

pub fn current_mime_types() -> Vec<String> {
    serde_json::from_str::<CurrentSelection>(
        &fs::read_to_string(current_meta_path()).unwrap_or_default(),
    )
    .map(|meta| meta.mime_types)
    .unwrap_or_default()
}

pub fn history() -> Vec<ClipboardEntry> {
    serde_json::from_str(&fs::read_to_string(history_path()).unwrap_or_default())
        .unwrap_or_default()
}

pub fn clear_history() {
    let _ = fs::write(history_path(), "[]");
}

pub fn copy_bytes_to_wl_clipboard(data: &[u8]) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(data);
        }
    }
}
