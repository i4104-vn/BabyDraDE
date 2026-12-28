use crate::domain::shortcuts::Mods;
use crate::domain::GesturePolicy;
use common::ShortcutTarget;
use smithay::{
    desktop::Window,
    utils::{Logical, Point, Transform},
};

use super::QueryText;

pub(crate) trait SystemActions {
    fn gesture_config(&self) -> &GesturePolicy;
    fn touchpad_natural_scroll(&self) -> bool;
    fn mouse_natural_scroll(&self) -> bool;
    fn reload_input_config(&mut self);
    fn reload_config(&mut self);
    fn shortcut_command(&self, mods: Mods, keysym: u32) -> Option<String>;
    fn registered_shortcut(&self, mods: Mods, keysym: u32) -> Option<ShortcutTarget>;
    fn reload_shortcuts(&self);
    fn launch_command(&self, command: String);
    fn lock_screen(&self);
    fn trigger_screenshot(&self);
    fn open_settings(&mut self);
}

pub(crate) trait OverlayBridge {
    fn launcher_is_visible(&self) -> bool;
    fn launcher_arrow_pressed(&mut self, direction: i32) -> bool;
    fn launcher_move_selection(&mut self, direction: i32);
    fn launcher_arrow_released(&mut self, direction: i32);
    fn launcher_activate(&mut self);
    fn launcher_close(&mut self);
    fn launcher_toggle(&mut self);
    fn launcher_index_at(&self, position: Point<f64, Logical>) -> Option<usize>;
    fn launcher_launch(&mut self, index: usize);
    fn launcher_update_hover(&mut self, position: Point<f64, Logical>);
    fn launcher_drag_by(&mut self, slots: f64);
    fn launcher_finish_drag(&mut self);
    fn launcher_is_over_panel(&self, position: Point<f64, Logical>) -> bool;
    fn launcher_scroll_by(&mut self, slots: f64);

    fn launcher_search_is_active(&self) -> bool;
    fn launcher_search_text_mut(&mut self) -> &mut dyn QueryText;
    fn launcher_search_move(&mut self, delta: i32);
    fn launcher_search_escape(&mut self) -> bool;
    fn launcher_search_click(&mut self, position: Point<f64, Logical>) -> bool;

    fn cycle_alt_tab(&mut self, direction: common::enums::SwitcherDirection);
    fn begin_switcher_scrub(&mut self) -> Option<usize>;
    fn scrub_switcher(&mut self, start_x: f64, base_index: usize, current_x: f64);
    fn commit_switcher_selection(&mut self);
    fn switcher_is_active(&self) -> bool;
    fn switcher_tab_pressed(&mut self, direction: i32) -> bool;
    fn switcher_tab_released(&mut self, direction: i32);
    fn switcher_begin_close(&mut self);
    fn switcher_set_hover(&mut self, index: Option<usize>);
    fn switcher_drag_by(&mut self, slots: f64);
    fn switcher_finish_drag(&mut self);
    fn switcher_index_at(&self, point: (f64, f64), slide: f64) -> Option<usize>;
    fn switcher_slide(&self, panel_width: f64) -> f64;
    fn switcher_window_at(&self, index: usize) -> Option<Window>;
    fn switcher_selected_window(&self) -> Option<Window>;
}

pub(crate) trait RotationTarget {
    fn output_names(&self) -> Vec<String>;
    fn configured_transform(&self, name: &str) -> Option<Transform>;
    fn current_transform(&self, name: &str) -> Option<Transform>;
    fn apply_transforms(&mut self, transforms: &[(String, Transform)], touch: Transform);
}
