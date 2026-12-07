use std::cell::Cell;

thread_local! {
    static RELOAD_PENDING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn mark_reload() {
    RELOAD_PENDING.with(|pending| pending.set(true));
}

pub fn take_reload() -> bool {
    RELOAD_PENDING.with(|pending| pending.replace(false))
}
