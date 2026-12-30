pub mod bridge;
pub mod control;
pub mod island;
mod overlay;
mod shell_gate;
mod skeleton;
pub mod system;
mod view;

pub(crate) use shell_gate::TopbarHealth;
pub(crate) use skeleton::trigger_icon_pop;
pub(crate) use view::attach;
