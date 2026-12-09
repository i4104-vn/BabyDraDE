use crate::adapters::inbound::compositor::app::state::BabydraState;
use animation::{LayerLockFrame, LayerLockMotion};
use common::constants::lock::LOCK_NAMESPACE;
use smithay::{
    delegate_layer_shell,
    desktop::{layer_map_for_output, LayerSurface, WindowSurfaceType},
    output::Output,
    reexports::wayland_server::protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    utils::SERIAL_COUNTER,
    wayland::shell::wlr_layer::{
        KeyboardInteractivity, Layer, WlrLayerShellHandler, WlrLayerShellState,
    },
};
use std::sync::Mutex;
use tracing::{info, warn};

#[derive(Debug)]
enum LayerLockPhase {
    Entering(LayerLockMotion),
    Exiting(LayerLockMotion),
}

#[derive(Default)]
struct LayerLockState {
    phase: Option<LayerLockPhase>,
    entered: bool,
}

impl WlrLayerShellHandler for BabydraState {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.wayland.wlr_layer_shell_state
    }

    fn new_layer_surface(
        &mut self,
        surface: smithay::wayland::shell::wlr_layer::LayerSurface,
        output: Option<WlOutput>,
        _layer: Layer,
        namespace: String,
    ) {
        let output = output
            .and_then(|o| Output::from_resource(&o))
            .or_else(|| self.windows.space.outputs().next().cloned());

        if let Some(output) = output {
            info!(
                "LayerShell: Mapping new layer surface '{}' onto output '{}'",
                namespace,
                output.name()
            );
            let mut layer_map = layer_map_for_output(&output);
            let layer_surface = LayerSurface::new(surface, namespace);
            let _ = layer_map.map_layer(&layer_surface);
            layer_map.arrange();
            layer_surface.layer_surface().send_configure();
        } else {
            warn!(
                "LayerShell: No output available to map layer surface '{}'!",
                namespace
            );
        }
    }
}

delegate_layer_shell!(BabydraState);

pub(crate) fn handle_commit(state: &mut BabydraState, surface: &WlSurface) {
    let outputs: Vec<Output> = state.windows.space.outputs().cloned().collect();
    let mut should_focus = false;

    for output in &outputs {
        let mut layer_map = layer_map_for_output(output);
        if let Some(layer) = layer_map
            .layer_for_surface(surface, WindowSurfaceType::ALL)
            .cloned()
        {
            layer_map.arrange();
            if layer.layer_surface().has_pending_changes() {
                layer.layer_surface().send_configure();
            }

            if layer.namespace() == LOCK_NAMESPACE
                && layer_map
                    .layer_geometry(&layer)
                    .is_some_and(|geo| geo.size.w > 0 && geo.size.h > 0)
            {
                let bbox = layer.bbox();
                if bbox.size.w > 0 && bbox.size.h > 0 {
                    start_lock_enter_if_needed(&layer);
                }
            }

            if layer.can_receive_keyboard_focus() {
                let is_exclusive =
                    layer.cached_state().keyboard_interactivity == KeyboardInteractivity::Exclusive;
                if is_exclusive {
                    should_focus = true;
                }
            }
            break;
        }
    }

    if should_focus {
        if let Some(keyboard) = state.wayland.seat().get_keyboard() {
            if keyboard.current_focus().as_ref() != Some(surface) {
                let serial = SERIAL_COUNTER.next_serial();
                keyboard.set_focus(state, Some(surface.clone()), serial);
            }
        }
    }
}

fn start_lock_enter_if_needed(layer: &LayerSurface) {
    let lock_state = layer
        .user_data()
        .get_or_insert_threadsafe(|| Mutex::new(LayerLockState::default()));
    let mut guard = lock_state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.entered {
        return;
    }
    guard.entered = true;
    guard.phase = Some(LayerLockPhase::Entering(LayerLockMotion::entering()));
}

pub(crate) fn trigger_lock_exit(state: &BabydraState) {
    for output in state.windows.space.outputs() {
        let layer_map = layer_map_for_output(output);
        for layer in layer_map.layers() {
            if layer.namespace() != LOCK_NAMESPACE {
                continue;
            }
            let lock_state = layer
                .user_data()
                .get_or_insert_threadsafe(|| Mutex::new(LayerLockState::default()));
            let mut guard = lock_state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let frame = match &guard.phase {
                Some(LayerLockPhase::Entering(effect)) => effect.frame(),
                Some(LayerLockPhase::Exiting(_)) => continue,
                None => LayerLockFrame {
                    alpha: 1.0,
                    scale: 1.0,
                },
            };
            guard.entered = true;
            guard.phase = Some(LayerLockPhase::Exiting(LayerLockMotion::exiting_from(
                frame.alpha,
                frame.scale,
            )));
        }
    }
}

pub(crate) fn layer_lock_visual(layer: &LayerSurface) -> Option<(f32, f64)> {
    if layer.namespace() != LOCK_NAMESPACE {
        return None;
    }
    let lock_state = layer.user_data().get::<Mutex<LayerLockState>>()?;
    let mut guard = lock_state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match &guard.phase {
        Some(LayerLockPhase::Entering(effect)) => {
            let frame = effect.frame();
            if !effect.is_animating() {
                guard.phase = None;
                return None;
            }
            Some((frame.alpha, frame.scale))
        }
        Some(LayerLockPhase::Exiting(effect)) => {
            let frame = effect.frame();
            Some((frame.alpha, frame.scale))
        }
        None => None,
    }
}
