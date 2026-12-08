use crate::adapters::inbound::compositor::app::{
    bus::BusHost,
    state::{ConfigSnapshot, InputState, OverlayState, RenderState},
};
use crate::adapters::inbound::compositor::modules::{
    wayland::{clipboard::ClipboardState, WaylandRuntime},
    window::WindowRegistry,
};
use crate::adapters::inbound::compositor::overlays::capture::CaptureState;
use crate::adapters::inbound::ipc::BusSender;
use crate::adapters::inbound::tools::settings::SettingsLauncher;
use smithay::{
    desktop::{PopupManager, Window},
    reexports::{
        calloop::LoopSignal,
        wayland_server::{
            backend::{ClientData, ClientId, DisconnectReason},
            DisplayHandle,
        },
    },
    wayland::compositor::CompositorClientState,
};
use std::{ffi::OsString, time::Instant};

#[derive(Default)]
pub(crate) struct ClientState {
    pub(crate) compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}

    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

pub(crate) struct RuntimeResources {
    pub(crate) start_time: Instant,
    pub(crate) socket_name: OsString,
    pub(crate) loop_signal: LoopSignal,
    pub(crate) popups: PopupManager,
    pub(crate) render: RenderState,
    pub(crate) settings: SettingsLauncher,
    pub(crate) capture: CaptureState,
}

pub(crate) struct CalloopData {
    pub(crate) state: BabydraState,
    pub(crate) display_handle: DisplayHandle,
    pub(crate) bus: BusHost,
}

pub(crate) struct BabydraState {
    pub(crate) bus: BusSender,
    pub(crate) wayland: WaylandRuntime,
    pub(crate) ime: ime::EngineRegistry,
    pub(crate) clipboard: ClipboardState,
    pub(crate) config: ConfigSnapshot,
    pub(crate) input: InputState,
    pub(crate) overlays: OverlayState,
    pub(crate) windows: WindowRegistry,
    pub(crate) show_desktop_minimized: Vec<Window>,
    pub(crate) resources: RuntimeResources,
}
