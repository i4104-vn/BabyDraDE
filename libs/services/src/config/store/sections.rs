use std::path::Path;

use serde::{de::DeserializeOwned, Serialize};

use super::io::{read_doc, write_doc};
use super::{empty_doc, table_mut};

/// Reports whether the document at `path` contains the named section.
pub fn has_section(path: &Path, section: &str) -> bool {
    read_doc(path).get(section).is_some()
}

/// Deserializes one section, falling back to `T::default()` when absent or invalid.
pub fn load_section<T>(path: &Path, section: &str) -> T
where
    T: DeserializeOwned + Default,
{
    read_doc(path)
        .get(section)
        .cloned()
        .and_then(|value| value.try_into().ok())
        .unwrap_or_default()
}

/// Deserializes a whole document, falling back to `T::default()` when invalid.
pub fn load_root<T>(path: &Path) -> T
where
    T: DeserializeOwned + Default,
{
    read_doc(path).try_into().unwrap_or_default()
}

/// Serializes `value` into one section of the document at `path`.
///
/// # Errors
///
/// Returns an error when serialization or the document write fails.
pub fn save_section<T>(path: &Path, section: &str, value: &T) -> std::io::Result<()>
where
    T: Serialize,
{
    let value = toml::Value::try_from(value)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    write_section_value(path, section, value)
}

/// Inserts a raw TOML value as one section and writes the document.
pub fn write_section_value(path: &Path, section: &str, value: toml::Value) -> std::io::Result<()> {
    let mut doc = read_doc(path);
    if !doc.is_table() {
        doc = empty_doc();
    }
    table_mut(&mut doc)?.insert(section.to_string(), value);
    write_doc(path, &doc)
}

/// Overwrites known root keys while leaving unknown keys in the document intact.
///
/// # Errors
///
/// Returns an error when serialization or the document write fails.
pub fn save_root_preserving_unknown<T>(path: &Path, value: &T) -> std::io::Result<()>
where
    T: Serialize,
{
    let new_doc = toml::Value::try_from(value)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    let Some(new_table) = new_doc.as_table() else {
        return write_doc(path, &new_doc);
    };

    let mut doc = read_doc(path);
    if !doc.is_table() {
        doc = empty_doc();
    }
    let table = table_mut(&mut doc)?;
    for (key, value) in new_table {
        table.insert(key.clone(), value.clone());
    }
    write_doc(path, &doc)
}

/// Moves listed sections from a legacy document into target documents.
///
/// # Errors
///
/// Returns an error when a target write or the legacy rewrite fails.
pub fn migrate_sections(legacy_path: &Path, targets: &[(&str, &Path)]) -> std::io::Result<bool> {
    let mut legacy = read_doc(legacy_path);
    let Some(table) = legacy.as_table_mut() else {
        return Ok(false);
    };

    let mut changed = false;
    for (section, target) in targets {
        if let Some(value) = table.remove(*section) {
            changed = true;
            if !has_section(target, section) {
                write_section_value(target, section, value)?;
            }
        }
    }

    if changed {
        write_doc(legacy_path, &legacy)?;
    }
    Ok(changed)
}
