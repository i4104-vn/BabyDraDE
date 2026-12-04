use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, RwLock};

static POSITIONS: LazyLock<RwLock<HashMap<String, (i32, i32)>>> =
    LazyLock::new(|| RwLock::new(load_from_disk()));
static DIRTY: AtomicBool = AtomicBool::new(false);

fn layout_path() -> PathBuf {
    super::get_config_dir().join("desktop.json")
}

fn load_from_disk() -> HashMap<String, (i32, i32)> {
    let path = layout_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn read_map() -> std::sync::RwLockReadGuard<'static, HashMap<String, (i32, i32)>> {
    match POSITIONS.read() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!("desktop layout lock poisoned; recovering cached positions");
            poisoned.into_inner()
        }
    }
}

fn write_map() -> std::sync::RwLockWriteGuard<'static, HashMap<String, (i32, i32)>> {
    match POSITIONS.write() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!("desktop layout lock poisoned; recovering cached positions");
            poisoned.into_inner()
        }
    }
}

pub fn get_all_positions() -> HashMap<String, (i32, i32)> {
    read_map().clone()
}

pub fn get_position(name: &str) -> Option<(i32, i32)> {
    read_map().get(name).copied()
}

/// Updates one icon position and marks the layout dirty on change.
pub fn set_position(name: String, x: i32, y: i32) {
    let mut map = write_map();
    if map.get(&name) != Some(&(x, y)) {
        map.insert(name, (x, y));
        DIRTY.store(true, Ordering::Relaxed);
    }
}

/// Applies a batch of icon positions from an owned vector.
pub fn set_positions(batch: Vec<(String, i32, i32)>) {
    set_positions_slice(&batch);
}

/// Applies a batch of icon positions from a borrowed slice.
pub fn set_positions_slice(batch: &[(String, i32, i32)]) {
    let mut map = write_map();
    let mut changed = false;
    for (name, x, y) in batch {
        if map.get(name) != Some(&(*x, *y)) {
            map.insert(name.clone(), (*x, *y));
            changed = true;
        }
    }
    if changed {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

/// Removes positions for icons that no longer exist.
pub fn cleanup_stale(existing_names: &[impl AsRef<str>]) {
    let mut map = write_map();
    let set: std::collections::HashSet<&str> =
        existing_names.iter().map(|name| name.as_ref()).collect();
    let initial_len = map.len();
    map.retain(|k, _| set.contains(k.as_str()));
    if map.len() != initial_len {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

/// Removes all stored icon positions.
pub fn clear() {
    let mut map = write_map();
    map.clear();
    DIRTY.store(true, Ordering::Relaxed);
}

/// Writes the cached layout to disk asynchronously when changes are pending.
pub fn flush_if_dirty() {
    if DIRTY
        .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
    {
        let data = read_map().clone();
        let path = layout_path();

        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        std::thread::spawn(move || match serde_json::to_string_pretty(&data) {
            Ok(json) => {
                if let Err(err) = std::fs::write(&path, json) {
                    tracing::warn!("failed to save desktop layout: {err}");
                }
            }
            Err(err) => tracing::warn!("failed to serialize desktop layout: {err}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poisoned_positions_lock_is_recovered_for_read_and_write() {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = POSITIONS.write().expect("acquire positions lock");
            panic!("poison positions lock");
        }));
        assert!(POSITIONS.is_poisoned());

        write_map().insert("poison_test".to_string(), (7, 9));
        assert_eq!(get_position("poison_test"), Some((7, 9)));
        let all = get_all_positions();
        assert_eq!(all.get("poison_test"), Some(&(7, 9)));
    }
}
