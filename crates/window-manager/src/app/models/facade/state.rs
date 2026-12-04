use std::sync::{Arc, Mutex};

use common::ShortcutTarget;

use crate::core::models::policy::GesturePolicy;
use crate::core::shortcuts::app::{ShortcutRegistry, ShortcutService};
use crate::core::shortcuts::Mods;
use crate::modules::input::models::ImeChordState;
use crate::shared::ports::LoadGesturePolicy;

pub(crate) use crate::modules::wayland::clipboard::ClipboardState;
pub(crate) use crate::modules::wayland::WaylandRuntime;
pub(crate) use crate::modules::window::WindowRegistry;

use std::collections::HashSet;
use std::time::Instant;

use smithay::{
    backend::input::TouchSlot,
    desktop::Window,
    input::pointer::CursorIcon,
    utils::{Logical, Point, Transform},
};

use crate::modules::window::interaction::{
    MoveState, OverlayTouchState, ResizeState, TouchGestureBuffer, TrackpadSwipeBuffer,
};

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

pub(crate) use state::OverlayState;

mod state {

    use crate::modules::shell::launcher::LauncherState;
    use crate::modules::shell::switcher::models::AltTabSwitcher;
    use crate::modules::shell::{
        desktop::native::DesktopOverlay, topbar::native::TopbarOverlay, EdgeGestureOverlay,
    };

    pub(crate) struct OverlayState {
        pub(crate) alt_tab_switcher: Option<AltTabSwitcher>,
        pub(crate) launcher: LauncherState,
        pub(crate) desktop: DesktopOverlay,
        pub(crate) topbar: TopbarOverlay,
        pub(crate) edge_gesture: EdgeGestureOverlay,
    }

    impl OverlayState {
        pub(crate) fn new() -> Self {
            Self {
                alt_tab_switcher: None,
                launcher: LauncherState::new(),
                desktop: DesktopOverlay::new(),
                topbar: TopbarOverlay::new(),
                edge_gesture: EdgeGestureOverlay::new(),
            }
        }
    }
}

use crate::modules::blur::BlurEngine;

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
    registry: Arc<ShortcutRegistry>,
}

impl ConfigSnapshot {
    pub(crate) fn new(
        load_gesture_policy: LoadGesturePolicy,
        shortcuts: Arc<ShortcutService>,
        registry: Arc<ShortcutRegistry>,
    ) -> Self {
        Self {
            touchpad_natural_scroll: services::config::load_touchpad_config().natural_scroll,
            mouse_natural_scroll: services::config::load_mouse_config().natural_scroll,
            gesture_config: load_gesture_policy(),
            load_gesture_policy,
            shortcuts,
            registry,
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
        self.registry.target_for(mods, keysym)
    }

    pub(crate) fn reload_shortcuts(&self) {
        self.shortcuts.reload();
    }

    pub(crate) fn launch_command(&self, command: String) {
        self.shortcuts.launch(command);
    }
}
