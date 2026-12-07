use std::cell::Cell;

thread_local! {
    static RELOAD_PENDING: Cell<bool> = const { Cell::new(false) };
}

/// Marks a pending config reload event for the desktop wallpaper.
pub(crate) fn mark_reload() {
    RELOAD_PENDING.with(|pending| pending.set(true));
}

/// Returns and clears the pending config reload flag.
pub fn take_reload() -> bool {
    RELOAD_PENDING.with(|pending| pending.replace(false))
}
