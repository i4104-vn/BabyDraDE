use crate::adapters::inbound::compositor::app::state::BabydraState;
use animation::{Easing, Tween};
use common::constants::lock::{LOCK_FADE_IN_DURATION, LOCK_FADE_OUT_DURATION, LOCK_NAMESPACE};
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

const ENTER_SCALE_START: f64 = 1.07;
const EXIT_SCALE_END: f64 = 1.05;

#[derive(Debug)]
enum LayerLockPhase {
    Entering {
        tween: Tween,
    },
    Exiting {
        tween: Tween,
        from_alpha: f32,
        from_scale: f64,
    },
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
    guard.phase = Some(LayerLockPhase::Entering {
        tween: Tween::new(0.0, 1.0, LOCK_FADE_IN_DURATION, Easing::EaseOutQuart),
    });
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
            let (from_alpha, from_scale) = match &guard.phase {
                Some(LayerLockPhase::Entering { tween }) => {
                    let p = tween.value().clamp(0.0, 1.0);
                    (p as f32, ENTER_SCALE_START - (ENTER_SCALE_START - 1.0) * p)
                }
                Some(LayerLockPhase::Exiting { .. }) => continue,
                None => (1.0, 1.0),
            };
            guard.entered = true;
            guard.phase = Some(LayerLockPhase::Exiting {
                tween: Tween::new(0.0, 1.0, LOCK_FADE_OUT_DURATION, Easing::EaseInOutCubic),
                from_alpha,
                from_scale,
            });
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
        Some(LayerLockPhase::Entering { tween }) => {
            let p = tween.value().clamp(0.0, 1.0);
            if !tween.is_animating() {
                guard.phase = None;
                return None;
            }
            let scale = ENTER_SCALE_START - (ENTER_SCALE_START - 1.0) * p;
            Some((p as f32, scale))
        }
        Some(LayerLockPhase::Exiting {
            tween,
            from_alpha,
            from_scale,
        }) => {
            let p = tween.value().clamp(0.0, 1.0);
            let alpha = (*from_alpha * (1.0 - p as f32)).max(0.0);
            let scale = *from_scale + (EXIT_SCALE_END - *from_scale) * p;
            Some((alpha, scale))
        }
        None => None,
    }
}
