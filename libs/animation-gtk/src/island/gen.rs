
use std::cell::Cell;

thread_local! {
    static CURRENT_ANIM_GEN: Cell<u64> = const { Cell::new(0) };
}

pub fn next_anim_gen() -> u64 {
    CURRENT_ANIM_GEN.with(|g| {
        let next = g.get() + 1;
        g.set(next);
        next
    })
}

pub fn current_anim_gen() -> u64 {
    CURRENT_ANIM_GEN.with(|g| g.get())
}
