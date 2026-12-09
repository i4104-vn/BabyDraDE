use super::{CustomRenderElements, LayerBlurId};
use crate::adapters::inbound::compositor::modules::blur::{BlurEngine, BlurRenderElement};
use crate::adapters::inbound::compositor::modules::wayland::protocols::layer_shell::layer_lock_visual;
use smithay::{
    backend::renderer::{
        element::{
            surface::WaylandSurfaceRenderElement,
            utils::{CropRenderElement, RescaleRenderElement},
            AsRenderElements, Id,
        },
        glow::GlowRenderer,
    },
    desktop::layer_map_for_output,
    output::Output,
    utils::{Point, Rectangle, Scale},
    wayland::shell::wlr_layer::Layer,
};
use std::sync::{Arc, Mutex};

pub(crate) fn render_layer_surfaces(
    renderer: &mut GlowRenderer,
    output: &Output,
    scale: Scale<f64>,
    layers_filter: &[Layer],
    blur: Option<&BlurEngine>,
    blur_engine: Option<&Arc<Mutex<BlurEngine>>>,
) -> Vec<CustomRenderElements> {
    let layer_map = layer_map_for_output(output);
    let mut elements = Vec::new();
    for layer in layer_map.layers().rev() {
        if layers_filter.contains(&layer.layer()) {
            if let Some(geo) = layer_map.layer_geometry(layer) {
                let (alpha, zoom) = layer_lock_visual(layer).unwrap_or((1.0, 1.0));
                if alpha <= 0.001 {
                    continue;
                }

                let render_loc = geo.loc.to_physical_precise_round(scale);

                let should_blur =
                    if layer.layer() == Layer::Background || layer.namespace().contains("topbar") {
                        false
                    } else {
                        blur.is_some_and(|engine| engine.matches_layer(layer.namespace()))
                    };

                let raw_surfaces = layer
                    .render_elements::<WaylandSurfaceRenderElement<GlowRenderer>>(
                        renderer, render_loc, scale, alpha,
                    );

                if (zoom - 1.0).abs() > 0.0005 {
                    let phys_size = geo.size.to_physical_precise_round(scale);
                    let origin = Point::from((
                        render_loc.x + phys_size.w / 2,
                        render_loc.y + phys_size.h / 2,
                    ));
                    let crop_rect = Rectangle::new(render_loc, phys_size);
                    for elem in raw_surfaces {
                        let rescaled =
                            RescaleRenderElement::from_element(elem, origin, Scale::from(zoom));
                        if let Some(cropped) =
                            CropRenderElement::from_element(rescaled, scale, crop_rect)
                        {
                            elements.push(CustomRenderElements::LayerRescaled(cropped));
                        }
                    }
                } else {
                    elements.extend(raw_surfaces.into_iter().map(CustomRenderElements::Surface));
                }

                if should_blur {
                    if let (Some(engine), Some(engine_lock)) = (blur, blur_engine) {
                        let corner_radius = engine.params.corner_radius;
                        let blur_area = Rectangle::new(geo.loc, geo.size);

                        let blur_id = layer
                            .user_data()
                            .get_or_insert_threadsafe(|| LayerBlurId(Id::new()))
                            .0
                            .clone();

                        let blur_elem = BlurRenderElement::new(
                            blur_id,
                            blur_area,
                            corner_radius,
                            engine_lock.clone(),
                        );
                        elements.push(CustomRenderElements::Blur(blur_elem));
                    }
                }
            }
        }
    }
    elements
}
