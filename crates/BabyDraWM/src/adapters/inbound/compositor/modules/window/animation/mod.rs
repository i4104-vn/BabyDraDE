mod frame;
mod implementation;
mod lifecycle;

pub(crate) use crate::adapters::inbound::compositor::modules::window::models::animation::WindowAnimationRenderParams;
pub(crate) use frame::window_animation_frame;
pub(crate) use implementation::render_animated_window;
pub(crate) use lifecycle::{
    cancel_minimizing_animation, is_window_exiting, start_window_minimizing, start_window_opening,
    start_window_restoring, start_window_transition,
};
