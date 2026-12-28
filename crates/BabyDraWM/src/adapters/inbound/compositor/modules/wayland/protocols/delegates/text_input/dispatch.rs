use super::handler::CompositorTextInputState;
use crate::adapters::inbound::compositor::app::state::BabydraState;
use smithay::reexports::{
    wayland_protocols::wp::text_input::zv3::server::{
        zwp_text_input_manager_v3::{self, ZwpTextInputManagerV3},
        zwp_text_input_v3::{self, ZwpTextInputV3},
    },
    wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New},
};

impl GlobalDispatch<ZwpTextInputManagerV3, (), BabydraState> for BabydraState {
    fn bind(
        _: &mut BabydraState,
        _: &DisplayHandle,
        _: &Client,
        resource: New<ZwpTextInputManagerV3>,
        _: &(),
        data_init: &mut DataInit<'_, BabydraState>,
    ) {
        data_init.init(resource, ());
    }
}

impl Dispatch<ZwpTextInputManagerV3, (), BabydraState> for BabydraState {
    fn request(
        state: &mut BabydraState,
        _: &Client,
        _: &ZwpTextInputManagerV3,
        request: zwp_text_input_manager_v3::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, BabydraState>,
    ) {
        if let zwp_text_input_manager_v3::Request::GetTextInput { id, seat: _ } = request {
            let resource = data_init.init(id, ());
            state.wayland.seat.text_input.add(resource);
        }
    }
}

impl Dispatch<ZwpTextInputV3, (), BabydraState> for BabydraState {
    fn request(
        state: &mut BabydraState,
        _: &Client,
        resource: &ZwpTextInputV3,
        request: zwp_text_input_v3::Request,
        _: &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, BabydraState>,
    ) {
        state.wayland.seat.text_input.request(resource, request);
    }

    fn destroyed(
        state: &mut BabydraState,
        _: smithay::reexports::wayland_server::backend::ClientId,
        resource: &ZwpTextInputV3,
        _: &(),
    ) {
        state.wayland.seat.text_input.remove(resource);
    }
}

pub(super) fn _keep_state_type(_: &CompositorTextInputState) {}
