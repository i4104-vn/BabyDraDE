use super::surfaces::build_surfaces;
use crate::adapters::inbound::compositor::app::state::CalloopData;
use crate::adapters::inbound::compositor::platform::udev::models::{
    GpuActivation, GpuContext, GpuInitResult,
};
use smithay::{
    backend::{
        allocator::{
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
            Format,
        },
        drm::{DrmDevice, DrmDeviceFd, DrmNode, NodeType},
        egl::{EGLContext, EGLDisplay},
        renderer::{glow::GlowRenderer, ImportDma},
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
    },
    reexports::rustix::fs::OFlags,
    utils::DeviceFd,
};
use std::error::Error;
use std::path::Path;
use tracing::{info, warn};

pub(crate) fn open_gpu(path: &Path, session: &mut LibSeatSession) -> Option<GpuContext> {
    let owned_fd = match session.open(path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY) {
        Ok(fd) => fd,
        Err(err) => {
            warn!("Failed to open GPU {:?} via LibSeat: {err}", path);
            return None;
        }
    };

    let device_fd = DeviceFd::from(owned_fd);
    let drm_device_fd = DrmDeviceFd::new(device_fd);

    let (mut drm_device, drm_notifier) = match DrmDevice::new(drm_device_fd.clone(), false) {
        Ok(dev) => dev,
        Err(err) => {
            warn!("Failed to initialize DrmDevice on {:?}: {err}", path);
            return None;
        }
    };

    let gbm_device: GbmDevice<DrmDeviceFd> = match GbmDevice::new(drm_device_fd.clone()) {
        Ok(gbm) => gbm,
        Err(err) => {
            warn!("Failed to create GbmDevice on {:?}: {err}", path);
            drm_device.pause();
            return None;
        }
    };

    let allocator = GbmAllocator::new(gbm_device.clone(), GbmBufferFlags::RENDERING);
    let exporter =
        smithay::backend::drm::exporter::gbm::GbmFramebufferExporter::new(gbm_device.clone(), None);

    // SAFETY: `gbm_device` was created from the live DRM device above and remains owned here.
    let egl_display = match unsafe { EGLDisplay::new(gbm_device.clone()) } {
        Ok(disp) => disp,
        Err(err) => {
            warn!("Failed to create EGLDisplay on {:?}: {err}", path);
            drm_device.pause();
            return None;
        }
    };

    let egl_context = match EGLContext::new(&egl_display) {
        Ok(ctx) => ctx,
        Err(err) => {
            warn!("Failed to create EGLContext on {:?}: {err}", path);
            drm_device.pause();
            return None;
        }
    };

    // SAFETY: `egl_context` was created from the live EGL display and is consumed exactly once.
    let renderer = match unsafe { GlowRenderer::new(egl_context) } {
        Ok(ren) => ren,
        Err(err) => {
            warn!("Failed to initialize GlowRenderer on {:?}: {err}", path);
            drm_device.pause();
            return None;
        }
    };

    let renderer_formats: Vec<Format> = <GlowRenderer as ImportDma>::dmabuf_formats(&renderer)
        .into_iter()
        .collect();

    Some(GpuContext {
        path: path.to_path_buf(),
        drm_device,
        drm_notifier,
        gbm_device,
        allocator,
        exporter,
        renderer,
        renderer_formats,
    })
}

pub(crate) fn try_init_gpu(
    path: &Path,
    session: &mut LibSeatSession,
    data: &mut CalloopData,
) -> Option<GpuActivation> {
    let mut gpu: GpuContext = open_gpu(path, session)?;

    let surfaces = build_surfaces(&mut gpu, data);
    if surfaces.is_empty() {
        gpu.drm_device.pause();
        return None;
    }

    info!(
        "GPU {:?} successfully activated with {} display surface(s).",
        path,
        surfaces.len()
    );

    let GpuContext {
        drm_device,
        drm_notifier,
        gbm_device,
        renderer,
        ..
    } = gpu;

    Some((drm_device, drm_notifier, surfaces, renderer, gbm_device))
}

pub(crate) fn scan_and_init_gpu(
    session: &mut LibSeatSession,
    seat_name: &str,
    data: &mut CalloopData,
) -> Result<GpuInitResult, Box<dyn Error>> {
    let udev_backend = UdevBackend::new(seat_name).map_err(|err| {
        std::io::Error::other(format!(
            "Failed to initialize udev scanner on seat '{seat_name}': {err}"
        ))
    })?;

    info!("Scanning DRM devices via udev...");
    let mut candidate_gpus = Vec::new();
    for (_dev_id, path) in udev_backend.device_list() {
        info!("Udev detected device: {:?}", path);
        if let Ok(node) = DrmNode::from_path(path) {
            info!("  -> DrmNode type: {:?}", node.ty());
            if node.ty() == NodeType::Primary {
                candidate_gpus.push(path.to_path_buf());
            }
        }
    }

    info!(
        "Found {} candidate primary DRM GPU(s): {:?}",
        candidate_gpus.len(),
        candidate_gpus
    );

    for primary_gpu_path in candidate_gpus {
        info!("Attempting initialization on GPU: {:?}", primary_gpu_path);

        if let Some((drm_device, drm_notifier, surfaces, renderer, gbm_device)) =
            try_init_gpu(&primary_gpu_path, session, data)
        {
            return Ok(GpuInitResult {
                drm_device,
                drm_notifier,
                surfaces,
                renderer,
                gbm_device,
                udev_backend,
            });
        }
    }

    Err(Box::new(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        concat!(
            "Could not activate any DRM GPU with connected displays. ",
            "Check GPU drivers and monitor cables.",
        ),
    )))
}
