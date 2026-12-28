use crate::adapters::inbound::compositor::app::models::runtime::BabydraState;
use crate::adapters::inbound::compositor::overlays::{capture, launcher::search::SearchText};
use crate::adapters::inbound::compositor::ports::{
    CaretSelection, CaretUnit, QueryText, SystemActions,
};
use crate::adapters::inbound::ipc::{Event, LOCK_TOPIC};
use crate::domain::shortcuts::Mods;
use crate::domain::GesturePolicy;
use common::ShortcutTarget;

impl QueryText for SearchText {
    fn insert(&mut self, text: &str) {
        SearchText::insert(self, text);
    }
    fn backspace(&mut self) {
        SearchText::backspace(self);
    }
    fn delete(&mut self) {
        SearchText::delete(self);
    }
    fn delete_word(&mut self) {
        SearchText::delete_word(self);
    }
    fn move_caret(&mut self, direction: i32, unit: CaretUnit, selection: CaretSelection) {
        SearchText::move_caret(self, direction, unit, selection);
    }
    fn home(&mut self, selection: CaretSelection) {
        SearchText::home(self, selection);
    }
    fn end(&mut self, selection: CaretSelection) {
        SearchText::end(self, selection);
    }
    fn select_all(&mut self) {
        SearchText::select_all(self);
    }
}

impl SystemActions for BabydraState {
    fn gesture_config(&self) -> &GesturePolicy {
        self.config.gesture_config()
    }

    fn touchpad_natural_scroll(&self) -> bool {
        self.config.touchpad_natural_scroll()
    }

    fn mouse_natural_scroll(&self) -> bool {
        self.config.mouse_natural_scroll()
    }

    fn reload_input_config(&mut self) {
        BabydraState::reload_input_config(self);
    }

    fn reload_config(&mut self) {
        BabydraState::reload_config(self);
    }

    fn shortcut_command(&self, mods: Mods, keysym: u32) -> Option<String> {
        self.config.shortcut_command(mods, keysym)
    }

    fn registered_shortcut(&self, mods: Mods, keysym: u32) -> Option<ShortcutTarget> {
        self.config.registered_target(mods, keysym)
    }

    fn reload_shortcuts(&self) {
        self.config.reload_shortcuts();
    }

    fn launch_command(&self, command: String) {
        self.config.launch_command(command);
    }

    fn lock_screen(&self) {
        if let Err(error) = self.bus.publish(LOCK_TOPIC, &Event::LockScreen) {
            tracing::warn!("failed to request lock screen: {error}");
        }
    }

    fn trigger_screenshot(&self) {
        capture::trigger(&self.resources.capture);
    }

    fn open_settings(&mut self) {
        self.resources.settings.spawn();
    }
}
