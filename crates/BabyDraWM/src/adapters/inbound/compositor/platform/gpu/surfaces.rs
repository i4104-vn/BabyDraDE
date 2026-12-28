use crate::adapters::inbound::compositor::app::state::{BabydraState, CalloopData};
use crate::adapters::{
    inbound::compositor::platform::models::{GpuContext, SurfaceData},
    outbound::display,
};
use smithay::{
    backend::{allocator::Fourcc, drm::compositor::DrmCompositor},
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::drm::control::ModeTypeFlags,
};
use smithay_drm_extras::drm_scanner::{DrmScanEvent, DrmScanner, SimpleCrtcMapper};
use tracing::{info, warn};

pub(crate) fn build_surfaces(gpu: &mut GpuContext, data: &mut CalloopData) -> Vec<SurfaceData> {
    let mut scanner: DrmScanner<SimpleCrtcMapper> = DrmScanner::new();
    let scan_result = match scanner.scan_connectors(&gpu.drm_device) {
        Ok(res) => res,
        Err(err) => {
            warn!("Failed to scan connectors on {:?}: {err}", gpu.path);
            return Vec::new();
        }
    };

    let mut surfaces: Vec<SurfaceData> = Vec::new();
    for event in scan_result {
        if let DrmScanEvent::Connected {
            connector,
            crtc: Some(crtc),
        } = event
        {
            let modes = connector.modes();
            if let Some(preferred_mode) = modes
                .iter()
                .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
                .or_else(|| modes.first())
            {
                let drm_mode = *preferred_mode;
                let mode_size = drm_mode.size();
                let smithay_mode = Mode {
                    size: (i32::from(mode_size.0), i32::from(mode_size.1)).into(),
                    refresh: (drm_mode.vrefresh() * 1000) as i32,
                };

                let conn_name = format!(
                    "{}-{}",
                    connector.interface().as_str(),
                    connector.interface_id()
                );
                info!(
                    "Attached display output '{}' ({}x{}@{}Hz) on GPU {:?}",
                    conn_name,
                    smithay_mode.size.w,
                    smithay_mode.size.h,
                    smithay_mode.refresh / 1000,
                    gpu.path
                );

                let transform = display::configured_transform(&conn_name)
                    .unwrap_or_else(|| display::landscape_fallback(smithay_mode.size));
                info!("Display '{}' initial transform: {transform:?}", conn_name);

                let output = Output::new(
                    conn_name,
                    PhysicalProperties {
                        size: (0, 0).into(),
                        subpixel: Subpixel::Unknown,
                        make: "BabyDraDE".into(),
                        model: "DRM-KMS".into(),
                    },
                );

                let _global = output.create_global::<BabydraState>(&data.display_handle);
                output.change_current_state(
                    Some(smithay_mode),
                    Some(transform),
                    None,
                    Some((0, 0).into()),
                );
                output.set_preferred(smithay_mode);
                data.state.windows.space.map_output(&output, (0, 0));
                if let Some(geo) = data.state.windows.space.output_geometry(&output) {
                    data.state.input.pointer_location = smithay::utils::Point::from((
                        f64::from(geo.loc.x) + f64::from(geo.size.w) / 2.0,
                        f64::from(geo.loc.y) + f64::from(geo.size.h) / 2.0,
                    ));
                }

                let planes = gpu.drm_device.planes(&crtc).ok();
                if let Ok(drm_surface) =
                    gpu.drm_device
                        .create_surface(crtc, drm_mode, &[connector.handle()])
                {
                    if let Ok(compositor) = DrmCompositor::new(
                        &output,
                        drm_surface,
                        planes,
                        gpu.allocator.clone(),
                        gpu.exporter.clone(),
                        [Fourcc::Argb8888, Fourcc::Xrgb8888],
                        gpu.renderer_formats.clone(),
                        (0, 0).into(),
                        Some(gpu.gbm_device.clone()),
                    ) {
                        surfaces.push(SurfaceData { compositor, output });
                    }
                }
            }
        }
    }

    surfaces
}
