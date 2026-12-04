use std::error::Error;
use std::fmt;

use smithay::reexports::calloop::channel::Event;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use tracing::info;

use crate::{
    app::bootstrap::autostart,
    infra::{self as backends, process::process::ProcessLauncher},
};

use super::{bootstrap, wiring::Wiring};

#[derive(Debug)]
struct ClipboardChannelError(smithay::reexports::calloop::Error);

impl fmt::Display for ClipboardChannelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed to register clipboard completion channel")
    }
}

impl Error for ClipboardChannelError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

pub(crate) fn run_loop(mut wiring: Wiring<'_>) -> Result<(), Box<dyn Error>> {
    let Wiring {
        event_loop,
        data,
        host_has_display,
    } = &mut wiring;

    let (clipboard_tx, clipboard_rx) =
        smithay::reexports::calloop::channel::channel::<Option<String>>();
    data.state.clipboard.sender = Some(clipboard_tx);
    event_loop
        .handle()
        .insert_source(clipboard_rx, |event, _, data| {
            if let Event::Msg(mime) = event {
                data.state.complete_clipboard_capture(mime);
            }
        })
        .map_err(|err| ClipboardChannelError(err.error))?;

    backends::init(event_loop, data, *host_has_display)?;

    let _ = data
        .state
        .bus
        .publish("bus/ready", &crate::protocol::Event::CompositorReady);

    crate::modules::auto_rotate::spawn(event_loop);

    bootstrap::export_wayland_display(&data.state.resources.socket_name);

    event_loop.handle().insert_source(
        Timer::from_duration(std::time::Duration::from_millis(16)),
        |_, _, _| {
            gtk4::glib::MainContext::default().iteration(false);
            TimeoutAction::ToDuration(std::time::Duration::from_millis(16))
        },
    )?;

    let _shell_application = crate::modules::shell::initialize();

    info!(
        "BabyDraDE is running. Wayland socket: {}",
        data.state.resources.socket_name.to_string_lossy()
    );

    let children = autostart::start(
        &services::config::load_autostart_config().commands,
        &ProcessLauncher,
        data.state.resources.socket_name.as_os_str(),
    );

    let run_res = event_loop.run(None, data, |_| {});
    drop(_shell_application);

    info!("BabyDraDE compositor stopping, terminating autostart processes...");
    for mut child in children {
        let _ = child.kill();
        let _ = child.wait();
    }

    let _ = data
        .state
        .bus
        .publish("bus/shutdown", &crate::protocol::Event::Shutdown);
    data.state.bus.shutdown();

    run_res?;
    Ok(())
}
