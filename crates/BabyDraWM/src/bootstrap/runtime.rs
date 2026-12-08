use super::{autostart, container::Wiring, env};
use crate::adapters::{
    inbound::{
        compositor::{
            modules::auto_rotate,
            platform::{backend::winit, udev},
        },
        ipc,
    },
    outbound::process::ProcessLauncher,
};
use smithay::reexports::calloop::channel;
use std::error::Error;
use std::fmt;
use tracing::info;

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

    let (clipboard_tx, clipboard_rx) = channel::channel::<Option<String>>();
    data.state.clipboard.sender = Some(clipboard_tx);
    event_loop
        .handle()
        .insert_source(clipboard_rx, |event, _, data| {
            if let channel::Event::Msg(mime) = event {
                data.state.complete_clipboard_capture(mime);
            }
        })
        .map_err(|err| ClipboardChannelError(err.error))?;

    if *host_has_display {
        winit::init(event_loop, data)?;
    } else {
        udev::init(event_loop, data)?;
    }

    let _ = data
        .state
        .bus
        .publish("bus/ready", &ipc::Event::CompositorReady);

    auto_rotate::spawn(event_loop);

    env::export_wayland_display(&data.state.resources.socket_name);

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

    info!("BabyDraDE compositor stopping, terminating autostart processes...");
    for mut child in children {
        let _ = child.kill();
        let _ = child.wait();
    }

    let _ = data
        .state
        .bus
        .publish("bus/shutdown", &ipc::Event::Shutdown);
    data.state.bus.shutdown();

    run_res?;
    Ok(())
}
