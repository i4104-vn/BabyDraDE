use super::device::SurfaceData;
use smithay::backend::{
    allocator::gbm::GbmDevice,
    drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier},
    renderer::glow::GlowRenderer,
    udev::UdevBackend,
};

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
