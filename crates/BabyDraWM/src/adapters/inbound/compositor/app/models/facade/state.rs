use crate::adapters::inbound::compositor::modules::blur::BlurEngine;
use crate::adapters::inbound::compositor::modules::input::{
    ImeChordState, OverlayTouchState, TouchGestureBuffer,
};
pub(crate) use crate::adapters::inbound::compositor::modules::wayland::clipboard::ClipboardState;
pub(crate) use crate::adapters::inbound::compositor::modules::wayland::WaylandRuntime;
use crate::adapters::inbound::compositor::modules::window::models::interaction::{
    MoveState, ResizeState, TrackpadSwipeBuffer,
};
pub(crate) use crate::adapters::inbound::compositor::modules::window::WindowRegistry;
use crate::adapters::inbound::compositor::overlays::{
    launcher::LauncherState, switcher::models::AltTabSwitcher, EdgeGestureOverlay,
};
use crate::application::ports::LoadGesturePolicy;
use crate::application::shortcuts::registry::RegistrationError;
use crate::application::shortcuts::ShortcutService;
use crate::domain::shortcuts::Mods;
use crate::domain::GesturePolicy;
use common::{ShortcutBinding, ShortcutTarget};
use smithay::{
    backend::input::TouchSlot,
    desktop::Window,
    input::pointer::CursorIcon,
    utils::{Logical, Point, Transform},
};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Default)]
pub(crate) struct InputState {
    pub(crate) move_state: Option<MoveState>,
    pub(crate) resize_state: Option<ResizeState>,
    pub(crate) last_titlebar_click: Option<(Instant, Point<f64, Logical>, Window)>,
    pub(crate) trackpad_swipe: Option<TrackpadSwipeBuffer>,
    pub(crate) cursor_icon: CursorIcon,
    pub(crate) pointer_pressed_buttons: HashSet<u32>,
    pub(crate) touch_slots: HashSet<TouchSlot>,
    pub(crate) overlay_touch: Option<OverlayTouchState>,
    pub(crate) touch_gesture: TouchGestureBuffer,
    pub(crate) pointer_location: Point<f64, Logical>,
    pub(crate) cursor_visible: bool,
    pub(crate) pointer_input_locked: bool,
    pub(crate) forced_cursor: Option<CursorIcon>,
    pub(crate) touch_transform: Option<Transform>,
    pub(crate) ime_chord: ImeChordState,
}

impl InputState {
    pub(crate) fn new() -> Self {
        Self {
            move_state: None,
            resize_state: None,
            last_titlebar_click: None,
            trackpad_swipe: None,
            cursor_icon: CursorIcon::Default,
            pointer_pressed_buttons: HashSet::new(),
            touch_slots: HashSet::new(),
            overlay_touch: None,
            touch_gesture: TouchGestureBuffer::default(),
            pointer_location: Point::from((100.0, 100.0)),
            cursor_visible: false,
            pointer_input_locked: false,
            forced_cursor: None,
            touch_transform: None,
            ime_chord: ImeChordState::default(),
        }
    }
}

pub(crate) struct OverlayState {
    pub(crate) alt_tab_switcher: Option<AltTabSwitcher>,
    pub(crate) launcher: LauncherState,
    pub(crate) edge_gesture: EdgeGestureOverlay,
}

impl OverlayState {
    pub(crate) fn new() -> Self {
        Self {
            alt_tab_switcher: None,
            launcher: LauncherState::new(),
            edge_gesture: EdgeGestureOverlay::new(),
        }
    }
}

pub(crate) struct RenderState {
    pub(crate) blur_engine: Arc<Mutex<BlurEngine>>,
}

impl RenderState {
    pub(crate) fn new() -> Self {
        Self {
            blur_engine: Arc::new(Mutex::new(BlurEngine::new())),
        }
    }

    pub(crate) fn reload_config(&self) {
        let mut engine = self
            .blur_engine
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        engine.reload_config();
        tracing::info!(
            "Win+F5: Configuration reloaded from disk ({} app rules registered for blur)",
            engine.params.app_rules.len()
        );
    }
}

pub(crate) struct ConfigSnapshot {
    pub(crate) touchpad_natural_scroll: bool,
    pub(crate) mouse_natural_scroll: bool,
    pub(crate) gesture_config: GesturePolicy,
    load_gesture_policy: LoadGesturePolicy,
    shortcuts: Arc<ShortcutService>,
}

impl ConfigSnapshot {
    pub(crate) fn new(
        load_gesture_policy: LoadGesturePolicy,
        shortcuts: Arc<ShortcutService>,
    ) -> Self {
        Self {
            touchpad_natural_scroll: services::config::load_touchpad_config().natural_scroll,
            mouse_natural_scroll: services::config::load_mouse_config().natural_scroll,
            gesture_config: load_gesture_policy(),
            load_gesture_policy,
            shortcuts,
        }
    }

    pub(crate) fn reload(&mut self) {
        services::config::invalidate_cache();
        self.touchpad_natural_scroll = services::config::load_touchpad_config().natural_scroll;
        self.mouse_natural_scroll = services::config::load_mouse_config().natural_scroll;
        self.gesture_config = (self.load_gesture_policy)();
    }

    pub(crate) fn gesture_config(&self) -> &GesturePolicy {
        &self.gesture_config
    }

    pub(crate) fn touchpad_natural_scroll(&self) -> bool {
        self.touchpad_natural_scroll
    }

    pub(crate) fn mouse_natural_scroll(&self) -> bool {
        self.mouse_natural_scroll
    }

    pub(crate) fn shortcut_command(&self, mods: Mods, keysym: u32) -> Option<String> {
        self.shortcuts.command_for(mods, keysym)
    }

    pub(crate) fn registered_target(&self, mods: Mods, keysym: u32) -> Option<ShortcutTarget> {
        self.shortcuts.target_for(mods, keysym)
    }

    pub(crate) fn register_binding(
        &self,
        owner: &str,
        binding: ShortcutBinding,
    ) -> Result<(), RegistrationError> {
        self.shortcuts.register(owner, binding)
    }

    pub(crate) fn unregister_binding(&self, owner: &str, binding_id: &str) -> bool {
        self.shortcuts.unregister(owner, binding_id)
    }

    pub(crate) fn shortcut_bindings(&self) -> Vec<(String, ShortcutBinding)> {
        self.shortcuts.bindings()
    }

    pub(crate) fn reload_shortcuts(&self) {
        self.shortcuts.reload();
    }

    pub(crate) fn launch_command(&self, command: String) {
        self.shortcuts.launch(command);
    }
}
