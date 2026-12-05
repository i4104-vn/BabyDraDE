use std::{
    io::Read,
    os::unix::{io::OwnedFd, net::UnixStream},
    time::Duration,
};

use smithay::{
    input::Seat,
    reexports::{calloop::channel::Sender, wayland_server::DisplayHandle},
    wayland::selection::data_device::{
        request_data_device_client_selection, set_data_device_selection,
    },
};
use tracing::{info, warn};

use crate::app::state::BabydraState;
use crate::modules::wayland::clipboard::policy::preferred_mime;

#[derive(Default)]
pub(crate) struct ClipboardState {
    pending: Option<Vec<String>>,
    capture: Option<Vec<String>>,
    pub(crate) sender: Option<smithay::reexports::calloop::channel::Sender<Option<String>>>,
}

impl ClipboardState {
    pub(crate) fn note_client_selection(&mut self, mimes: Vec<String>) {
        if !mimes.is_empty() {
            self.pending = Some(mimes);
        }
    }

    pub(crate) fn update_clipboard(
        &mut self,
        seat: &Seat<BabydraState>,
        sender: Option<Sender<Option<String>>>,
    ) {
        if self.capture.is_some() {
            return;
        }
        let Some(mimes) = self.pending.take() else {
            return;
        };
        let Some(mime) = preferred_mime(&mimes) else {
            return;
        };

        let (mut reader, writer) = match UnixStream::pair() {
            Ok(pair) => pair,
            Err(err) => {
                warn!("Failed to create clipboard pipe: {err}");
                return;
            }
        };
        let fd: OwnedFd = writer.into();

        if let Err(err) = request_data_device_client_selection(seat, mime.clone(), fd) {
            warn!("Failed to request clipboard data for '{mime}': {err:?}");
            return;
        }

        let capture_mime = mime.clone();
        let capture_mimes = mimes.clone();
        let has_completion = sender.is_some();
        let spawned = threading::spawn_named("babydrade-clipboard", move || {
            let _ = reader.set_read_timeout(Some(Duration::from_secs(2)));
            let mut data = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => data.extend_from_slice(&buf[..n]),
                    Err(err)
                        if err.kind() == std::io::ErrorKind::TimedOut
                            || err.kind() == std::io::ErrorKind::Interrupted =>
                    {
                        break;
                    }
                    Err(_) => break,
                }
<<<<<<< HEAD
                if !data.is_empty() {
                    services::system::clipboard::store_selection(
                        &capture_mime,
                        &capture_mimes,
                        &data,
                    );
                    info!(
                        "Cached clipboard selection ({:?}, {} bytes)",
                        capture_mime,
                        data.len()
                    );
                }
                if let Some(sender) = sender {
                    let _ = sender.send((!data.is_empty()).then_some(capture_mime));
                }
            });
=======
            }
            if !data.is_empty() {
                services::system::clipboard::store_selection(&capture_mime, &capture_mimes, &data);
                info!(
                    "Cached clipboard selection ({:?}, {} bytes)",
                    capture_mime,
                    data.len()
                );
            }
            if let Some(sender) = sender {
                let _ = sender.send((!data.is_empty()).then_some(capture_mime));
            }
        });
>>>>>>> refs/remotes/origin/main

        match spawned {
            Ok(_) => {
                if has_completion {
                    self.capture = Some(mimes);
                }
            }
            Err(err) => warn!("Cannot spawn clipboard capture thread: {err}"),
        }
    }

    pub(crate) fn complete_clipboard_capture(
        &mut self,
        cached_mime: Option<String>,
        seat: &Seat<BabydraState>,
        display_handle: &DisplayHandle,
    ) {
        if self.capture.take().is_none() {
            return;
        }
        let Some(cached_mime) = cached_mime else {
            return;
        };

        let mut offered = vec![cached_mime.clone()];
        if common::constants::is_text_mime(&cached_mime) {
            for alias in common::constants::TEXT_MIME_ALIASES {
                if !offered.iter().any(|mime| mime == alias) {
                    offered.push((*alias).to_string());
                }
            }
        }

        info!("Owning clipboard selection with MIMEs: {:?}", offered);
        set_data_device_selection(display_handle, seat, offered, ());
    }
}
