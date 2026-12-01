pub(crate) use client::ClientState;
pub(crate) use runtime::RuntimeResources;
pub(crate) use state::{BabydraState, CalloopData};

mod client {

    use smithay::{
        reexports::wayland_server::backend::{ClientData, ClientId, DisconnectReason},
        wayland::compositor::CompositorClientState,
    };

    #[derive(Default)]
    pub(crate) struct ClientState {
        pub(crate) compositor_state: CompositorClientState,
    }

    impl ClientData for ClientState {
        fn initialized(&self, _client_id: ClientId) {}

        fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
    }
}

mod runtime {

    use std::{ffi::OsString, time::Instant};

    use smithay::{desktop::PopupManager, reexports::calloop::LoopSignal};

    use crate::app::state::RenderState;

    pub(crate) struct RuntimeResources {
        pub(crate) start_time: Instant,
        pub(crate) socket_name: OsString,
        pub(crate) loop_signal: LoopSignal,
        pub(crate) popups: PopupManager,
        pub(crate) render: RenderState,
    }
}

mod state {

    use crate::protocol::BusSender;
    use smithay::{desktop::Window, reexports::wayland_server::DisplayHandle};

    use crate::modules::window::WindowRegistry;

    use crate::{
        app::{
            bus::BusHost,
            state::{InputState, OverlayState},
        },
        modules::wayland::{clipboard::ClipboardState, WaylandRuntime},
        shared::config::snapshot::ConfigSnapshot,
    };

    use super::RuntimeResources;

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
}
