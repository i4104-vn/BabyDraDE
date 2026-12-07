use super::device::{SurfaceData, UdevState};
use crate::{
    adapters::inbound::compositor::app::state::CalloopData,
    adapters::inbound::compositor::modules::shell::SwitcherOverlay,
};
use smithay::backend::{
    allocator::gbm::GbmDevice,
    drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier},
    renderer::glow::GlowRenderer,
    udev::UdevBackend,
};
use std::cell::RefMut;

pub(crate) struct GpuInitResult {
    pub(crate) drm_device: DrmDevice,
    pub(crate) drm_notifier: DrmDeviceNotifier,
    pub(crate) surfaces: Vec<SurfaceData>,
    pub(crate) renderer: GlowRenderer,
    pub(crate) gbm_device: GbmDevice<DrmDeviceFd>,
    pub(crate) udev_backend: UdevBackend,
}

pub(crate) type GpuActivation = (
    DrmDevice,
    DrmDeviceNotifier,
    Vec<SurfaceData>,
    GlowRenderer,
    GbmDevice<DrmDeviceFd>,
);

pub(crate) struct FrameRenderContext<'a> {
    pub(crate) data: &'a mut CalloopData,
    pub(crate) udev: RefMut<'a, UdevState>,
    pub(crate) switcher: &'a mut SwitcherOverlay,
}
