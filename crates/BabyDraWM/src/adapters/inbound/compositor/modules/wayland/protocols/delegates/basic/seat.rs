use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::input::models::ImeChordState;
use smithay::{
    delegate_cursor_shape, delegate_output, delegate_pointer_gestures, delegate_seat,
    input::{pointer::CursorImageStatus, Seat, SeatHandler, SeatState},
    reexports::wayland_server::{protocol::wl_surface::WlSurface, Resource},
    wayland::{
        output::OutputHandler, selection::data_device::set_data_device_focus,
        tablet_manager::TabletSeatHandler,
    },
};

impl SeatHandler for BabydraState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        self.wayland.seat_state_mut()
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        if self.input.pointer_input_locked || self.input.forced_cursor.is_some() {
            return;
        }
        match image {
            CursorImageStatus::Hidden => self.input.cursor_visible = false,
            CursorImageStatus::Named(icon) => {
                self.input.cursor_icon = icon;
                self.input.cursor_visible = true;
            }
            CursorImageStatus::Surface(_) => self.input.cursor_visible = true,
        }
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        self.ime.reset_active();
        self.input.ime_chord = ImeChordState::default();
        let client =
            focused.and_then(|surface| self.wayland.display_handle.get_client(surface.id()).ok());
        set_data_device_focus(&self.wayland.display_handle, seat, client);

        self.wayland.seat.text_input.focus_changed(focused.cloned());
    }
}

delegate_seat!(BabydraState);
delegate_cursor_shape!(BabydraState);

impl TabletSeatHandler for BabydraState {}

impl OutputHandler for BabydraState {}

delegate_output!(BabydraState);

delegate_pointer_gestures!(BabydraState);
