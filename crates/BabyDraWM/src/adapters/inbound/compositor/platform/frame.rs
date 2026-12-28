use crate::adapters::inbound::compositor::app::state::BabydraState;
use smithay::{output::Output, reexports::wayland_server::DisplayHandle};
use std::time::Duration;

pub(crate) fn begin_frame(state: &mut BabydraState) {
    state.update_window_animations();
    state.update_clipboard();
    state.restack_always_on_top_windows();
}

pub(crate) fn send_frames(state: &mut BabydraState, output: &Output) {
    state.windows.space.elements().for_each(|window| {
        window.send_frame(
            output,
            state.resources.start_time.elapsed(),
            Some(Duration::ZERO),
            |_, _| Some(output.clone()),
        );
    });

    let layer_map = smithay::desktop::layer_map_for_output(output);
    for layer in layer_map.layers() {
        layer.send_frame(
            output,
            state.resources.start_time.elapsed(),
            Some(Duration::ZERO),
            |_, _| Some(output.clone()),
        );
    }
}

pub(crate) fn end_frame(state: &mut BabydraState, display_handle: &mut DisplayHandle) {
    state.windows.space.refresh();
    state.resources.popups.cleanup();
    let _ = display_handle.flush_clients();
}
