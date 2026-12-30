pub(crate) use crate::adapters::inbound::compositor::app::models::{
    BabydraState, CalloopData, ClientState, ClipboardState, ConfigSnapshot, InputState,
    OverlayState, RenderState, RuntimeResources, WaylandRuntime, WindowRegistry,
};
use crate::adapters::inbound::compositor::modules::input;
pub(crate) use crate::adapters::inbound::compositor::modules::window::cursor::resize_cursor_icon;
use crate::adapters::inbound::compositor::modules::window::hit_test::titlebar::hit_test;
pub(crate) use crate::adapters::inbound::compositor::modules::window::ops::{
    is_window_exiting, start_window_opening,
};
use crate::adapters::inbound::compositor::overlays::capture::CaptureState;
use crate::adapters::inbound::ipc::{BusSender, Event, CONFIG_RELOAD_TOPIC};
use crate::adapters::inbound::tools::settings::SettingsLauncher;
use crate::application::{ports::LoadGesturePolicy, shortcuts::ShortcutService};
use smithay::backend::input::{InputBackend, InputEvent};
use smithay::{
    desktop::PopupManager,
    input::pointer::CursorIcon,
    reexports::{
        calloop::{generic::Generic, EventLoop, Interest, PostAction},
        wayland_server::Display,
    },
    wayland::socket::ListeningSocketSource,
};
use std::{error::Error, ffi::OsString, sync::Arc, time::Instant};

impl BabydraState {
    pub(crate) fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>)
    where
        I::Device: 'static,
    {
        input::process_input_event(self, event);
    }

    pub(crate) fn new(
        event_loop: &mut EventLoop<'_, CalloopData>,
        display: Display<Self>,
        load_gesture_policy: LoadGesturePolicy,
        shortcuts: Arc<ShortcutService>,
        bus: BusSender,
    ) -> Result<Self, Box<dyn Error>> {
        let display_handle = display.handle();
        let wayland = WaylandRuntime::new(&display_handle);

        let socket_name = Self::init_wayland_listener(display, event_loop)?;
        let config = ConfigSnapshot::new(load_gesture_policy, shortcuts);

        Ok(Self {
            bus,
            wayland,
            ime: ime::builtin_registry(),
            clipboard: ClipboardState::default(),
            config,
            input: InputState::new(),
            overlays: OverlayState::new(),
            windows: WindowRegistry::new(is_window_exiting),
            show_desktop_minimized: Vec::new(),
            resources: RuntimeResources {
                start_time: Instant::now(),
                socket_name,
                loop_signal: event_loop.get_signal(),
                popups: PopupManager::default(),
                render: RenderState::new(),
                settings: SettingsLauncher::new(),
                capture: CaptureState::new(),
            },
        })
    }

    pub(crate) fn note_client_selection(&mut self, mimes: Vec<String>) {
        self.clipboard.note_client_selection(mimes);
    }

    pub(crate) fn update_clipboard(&mut self) {
        self.clipboard
            .update_clipboard(self.wayland.seat(), self.clipboard.sender.clone());
    }

    pub(crate) fn complete_clipboard_capture(&mut self, cached_mime: Option<String>) {
        self.clipboard.complete_clipboard_capture(
            cached_mime,
            self.wayland.seat(),
            &self.wayland.display_handle,
        );
    }
}

impl BabydraState {
    pub(super) fn init_wayland_listener(
        display: Display<Self>,
        event_loop: &mut EventLoop<'_, CalloopData>,
    ) -> Result<OsString, Box<dyn Error>> {
        let listening_socket = ListeningSocketSource::new_auto()?;
        let socket_name = listening_socket.socket_name().to_os_string();
        let loop_handle = event_loop.handle();

        loop_handle.insert_source(listening_socket, move |client_stream, _, state| {
            if let Err(error) = state
                .state
                .wayland
                .display_handle
                .insert_client(client_stream, Arc::new(ClientState::default()))
            {
                tracing::error!("failed to register Wayland client: {error}");
            }
        })?;

        loop_handle.insert_source(
            Generic::new(
                display,
                Interest::READ,
                smithay::reexports::calloop::Mode::Level,
            ),
            |_, display, state| {
                // SAFETY: `display` is owned by calloop's source and `state.state` is live.
                let dispatch = unsafe { display.get_mut().dispatch_clients(&mut state.state) };
                if let Err(error) = dispatch {
                    tracing::error!("Wayland client dispatch failed: {error}");
                }
                Ok(PostAction::Continue)
            },
        )?;

        Ok(socket_name)
    }
}

impl BabydraState {
    pub(crate) fn reload_input_config(&mut self) {
        self.config.reload();
    }
    pub(crate) fn reload_config(&mut self) {
        self.reload_input_config();
        self.resources.render.reload_config();
        let _ = self
            .bus
            .publish(CONFIG_RELOAD_TOPIC, &Event::ConfigReloaded);
    }
    pub(crate) fn effective_cursor_icon(&self) -> CursorIcon {
        if let Some(cursor) = self.input.forced_cursor {
            return cursor;
        }
        if let Some(ref resize) = self.input.resize_state {
            return resize_cursor_icon(resize.edges);
        }
        if self.input.move_state.is_some() {
            return CursorIcon::Grabbing;
        }

        let point = self.input.pointer_location;

        if let Some((_, _, edge)) = self.window_border_under(point) {
            return resize_cursor_icon(edge);
        }

        if let Some((window, location)) = self.window_under(point) {
            if matches!(
                hit_test(&window, location, point),
                Some(common::Action::Move)
            ) {
                return CursorIcon::Grab;
            }
        }

        self.input.cursor_icon
    }
}
