
use std::error::Error;
use std::sync::Arc;

use smithay::reexports::{calloop::EventLoop, wayland_server::Display};

use crate::{
    app::state::{BabydraState, CalloopData},
    core::shortcuts::{ShortcutRegistry, ShortcutService},
    infra::process::process::ShortcutCommandLauncher,
    shared::config::{gesture_policy, keymap as config},
    shortcuts as api,
};

use super::bootstrap;

pub(crate) struct Wiring<'a> {
    pub(crate) event_loop: EventLoop<'a, CalloopData>,
    pub(crate) data: CalloopData,
    pub(crate) host_has_display: bool,
}

pub(crate) fn build_state<'a>() -> Result<Wiring<'a>, Box<dyn Error>> {
    let shortcuts = Arc::new(ShortcutService::new(
        Arc::new(config::KeymapRepository),
        Arc::new(ShortcutCommandLauncher),
    ));
    config::spawn_watcher(shortcuts.shared().clone());

    let registry = Arc::new(ShortcutRegistry::new());
    api::publish(registry.clone());

    let host_has_display = std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("WAYLAND_SOCKET").is_some()
        || std::env::var_os("DISPLAY").is_some();

    let mut event_loop: EventLoop<'a, CalloopData> = EventLoop::try_new()?;
    let display: Display<BabydraState> = Display::new()?;
    let display_handle = display.handle();

    let (bus_host, bus_sender) = super::bus::build()?;
    let state = BabydraState::new(
        &mut event_loop,
        display,
        gesture_policy,
        shortcuts.clone(),
        registry.clone(),
        bus_sender,
    )?;

    bootstrap::export_toolkit_env();
    bootstrap::init_gtk();
    services::config::ensure_babydra_dirs();

    let mut data = CalloopData {
        state,
        display_handle,
        bus: bus_host,
    };
    super::bus::init(&mut event_loop, &mut data)?;

    Ok(Wiring {
        event_loop,
        data,
        host_has_display,
    })
}
