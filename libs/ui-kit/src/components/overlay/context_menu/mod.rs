use gtk4::prelude::*;
use gtk4::{Box, Button, Popover, PositionType};
use std::cell::RefCell;
use std::rc::Rc;
mod construct;
mod items;
mod models;
mod motion;
mod widget;
pub use items::{
    build_menu_button, create_danger_btn, create_danger_item, create_footer_box, create_footer_btn,
    create_group_header, create_menu_box, create_menu_for, create_menu_full, create_menu_item,
    create_menu_item_gicon, create_menu_item_resolved, create_menu_popover, create_menu_sens,
    create_menu_sep, create_menu_shortcut, create_menu_text, create_submenu_item,
    create_submenu_popover, menu_label, menu_row, resolve_icon,
};
pub use models::{
    any_open, dismiss_all, set_before_open_hook, set_visibility_hook, ContextMenu,
    ContextMenuBuilder,
};
pub use motion::{
    attach_open_animation, attach_popover_motion, cancel_exiting_popovers, is_popover_exiting,
    play_popover_enter, play_popover_exit, popdown_popover_animated, set_before_animation_hook,
};
