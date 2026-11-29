
use smithay::{
    input::{Seat, SeatState},
    reexports::wayland_server::DisplayHandle,
    wayland::{
        compositor::CompositorState,
        cursor_shape::CursorShapeManagerState,
        input_method::InputMethodManagerState,
        output::OutputManagerState,
        pointer_gestures::PointerGesturesState,
        selection::data_device::DataDeviceState,
        shell::{
            wlr_layer::WlrLayerShellState,
            xdg::{decoration::XdgDecorationState, XdgShellState},
        },
        shm::ShmState,
        text_input::TextInputManagerState,
        virtual_keyboard::VirtualKeyboardManagerState,
    },
};

use crate::app::state::BabydraState;

pub(crate) struct WaylandRuntime {
    pub(crate) display_handle: DisplayHandle,
    pub(crate) compositor_state: CompositorState,
    pub(crate) xdg_shell_state: XdgShellState,
    pub(crate) wlr_layer_shell_state: WlrLayerShellState,
    pub(crate) shm_state: ShmState,
    pub(crate) _extensions: ProtocolExtensions,
    pub(crate) seat: SeatRuntime,
}

pub(crate) struct ProtocolExtensions {
    pub(crate) _xdg_decoration_state: XdgDecorationState,
    pub(crate) _pointer_gestures_state: PointerGesturesState,
    pub(crate) _cursor_shape_state: CursorShapeManagerState,
    pub(crate) _output_manager_state: OutputManagerState,
    pub(crate) _text_input_state: TextInputManagerState,
    pub(crate) _input_method_state: InputMethodManagerState,
    pub(crate) _virtual_keyboard_state: VirtualKeyboardManagerState,
}

pub(crate) struct SeatRuntime {
    pub(crate) seat: Seat<BabydraState>,
    pub(crate) seat_state: SeatState<BabydraState>,
    pub(crate) data_device_state: DataDeviceState,
}

impl WaylandRuntime {
    pub(crate) fn new(display_handle: &DisplayHandle) -> Self {
        let compositor_state = CompositorState::new::<BabydraState>(display_handle);
        let xdg_shell_state = XdgShellState::new::<BabydraState>(display_handle);
        let xdg_decoration_state = XdgDecorationState::new::<BabydraState>(display_handle);
        let wlr_layer_shell_state = WlrLayerShellState::new::<BabydraState>(display_handle);
        let pointer_gestures_state = PointerGesturesState::new::<BabydraState>(display_handle);
        let cursor_shape_state = CursorShapeManagerState::new::<BabydraState>(display_handle);
        let shm_state = ShmState::new::<BabydraState>(display_handle, vec![]);
        let output_manager_state =
            OutputManagerState::new_with_xdg_output::<BabydraState>(display_handle);
        let data_device_state = DataDeviceState::new::<BabydraState>(display_handle);
        let text_input_state = TextInputManagerState::new::<BabydraState>(display_handle);
        let input_method_state =
            InputMethodManagerState::new::<BabydraState, _>(display_handle, |_| true);
        let virtual_keyboard_state =
            VirtualKeyboardManagerState::new::<BabydraState, _>(display_handle, |_| true);
        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(display_handle, "babydrade");

        seat.add_keyboard(Default::default(), 200, 25)
            .expect("failed to initialize the babydrade seat keyboard capability");
        seat.add_pointer();
        seat.add_touch();

        Self {
            display_handle: display_handle.clone(),
            compositor_state,
            xdg_shell_state,
            wlr_layer_shell_state,
            shm_state,
            _extensions: ProtocolExtensions {
                _xdg_decoration_state: xdg_decoration_state,
                _pointer_gestures_state: pointer_gestures_state,
                _cursor_shape_state: cursor_shape_state,
                _output_manager_state: output_manager_state,
                _text_input_state: text_input_state,
                _input_method_state: input_method_state,
                _virtual_keyboard_state: virtual_keyboard_state,
            },
            seat: SeatRuntime {
                seat,
                seat_state,
                data_device_state,
            },
        }
    }

    pub(crate) fn seat(&self) -> &Seat<BabydraState> {
        &self.seat.seat
    }

    pub(crate) fn seat_state_mut(&mut self) -> &mut SeatState<BabydraState> {
        &mut self.seat.seat_state
    }

    pub(crate) fn data_device_state(&self) -> &DataDeviceState {
        &self.seat.data_device_state
    }
}
