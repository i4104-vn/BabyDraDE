use super::device::UdevState;
use crate::adapters::inbound::compositor::{app::state::CalloopData, overlays::SwitcherOverlay};
use std::cell::RefMut;

pub(crate) struct FrameRenderContext<'a> {
    pub(crate) data: &'a mut CalloopData,
    pub(crate) udev: RefMut<'a, UdevState>,
    pub(crate) switcher: &'a mut SwitcherOverlay,
}
