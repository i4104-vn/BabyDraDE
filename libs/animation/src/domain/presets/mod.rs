mod lock_screen;
mod overlays;
mod presence;
mod slide;
mod window;

pub use lock_screen::{
    layer_enter_spec as layer_lock_enter_spec, layer_exit_spec as layer_lock_exit_spec,
    lock_art_spin_spec, lock_black_enter_spec, lock_black_exit_spec, lock_entry_hide_spec,
    lock_entry_reveal_spec, lock_view_to_media_spec, lock_view_to_password_spec,
    screen_enter_spec as lock_enter_spec, screen_exit_spec as lock_exit_spec, LayerLockFrame,
    LayerLockMotion, LockPose, LockScreenMotion, LOCK_MEDIA_SLOT, LOCK_PASSWORD_SLOT,
};
pub use overlays::{shake, SearchMotion, SwitcherMotion};
pub use presence::{
    fade, fade_after, fade_layer, pop, pop_after, AudioVisualizer, DockMotion, PanelMotion,
};
pub use slide::{
    resize_size, resize_width, resize_width_fade, resize_width_pop, slide_in, slide_in_after,
    slide_out,
};
pub use window::{WindowFrame, WindowMotion};
