pub(super) use super::super::models::animation::WindowAnimationRenderParams;
use crate::adapters::inbound::compositor::modules::blur::{BlurEngine, BlurRenderElement};
use crate::adapters::inbound::compositor::modules::render::elements::{
    ConstrainedSurface, CustomRenderElements, WindowBlurId,
};
pub(super) use smithay::{
    backend::renderer::{
        element::{
            utils::{ConstrainAlign, ConstrainScaleBehavior},
            Id,
        },
        glow::GlowRenderer,
    },
    desktop::{
        space::{constrain_space_element, ConstrainBehavior, ConstrainReference},
        Window,
    },
    utils::{Logical, Point, Rectangle, Scale, Size},
};
use std::sync::{Arc, Mutex};

pub(crate) fn render_animated_window(
    renderer: &mut GlowRenderer,
    window: &Window,
    location: Point<i32, Logical>,
    scale: Scale<f64>,
    blur_engine: Option<&Arc<Mutex<BlurEngine>>>,
    params: WindowAnimationRenderParams,
) -> Vec<CustomRenderElements> {
    let mut elements = Vec::new();

    let bbox = window.bbox();
    let geo = window.geometry();
    let base_size = match true {
        _ if bbox.size.w > 0 && bbox.size.h > 0 => bbox.size,
        _ if geo.size.w > 0 && geo.size.h > 0 => geo.size,
        _ => return elements,
    };

    let bbox_origin_x = f64::from(location.x) + f64::from(bbox.loc.x);
    let bbox_origin_y = f64::from(location.y) + f64::from(bbox.loc.y);
    let center_x = bbox_origin_x + f64::from(base_size.w) / 2.0;
    let center_y = bbox_origin_y + f64::from(base_size.h) / 2.0;

    let (constrain, effective_scale) = match params.target_rect {
        Some(target) => {
            let constrain = Rectangle::<i32, Logical>::new(
                Point::from((target.loc.x.round() as i32, target.loc.y.round() as i32)),
                Size::from((
                    (target.size.w.round() as i32).max(4),
                    (target.size.h.round() as i32).max(4),
                )),
            );
            let scale = if base_size.w > 0 {
                f64::from(constrain.size.w) / f64::from(base_size.w)
            } else {
                1.0
            };
            (constrain, scale)
        }
        None => {
            let new_w = (f64::from(base_size.w) * params.scale_factor).max(4.0);
            let new_h = (f64::from(base_size.h) * params.scale_factor).max(4.0);
            let new_x = center_x - new_w / 2.0;
            let new_y = center_y - new_h / 2.0;
            let constrain = Rectangle::<i32, Logical>::new(
                Point::from((new_x.round() as i32, new_y.round() as i32)),
                Size::from(((new_w.round() as i32).max(4), (new_h.round() as i32).max(4))),
            );
            (constrain, params.scale_factor)
        }
    };

    let behavior = ConstrainBehavior {
        reference: ConstrainReference::BoundingBox,
        behavior: ConstrainScaleBehavior::Stretch,
        align: ConstrainAlign::CENTER,
    };

    let effective_opacity = (params.base_opacity * params.alpha_factor).clamp(0.0, 1.0);

    let surfaces: Vec<CustomRenderElements> =
        constrain_space_element::<GlowRenderer, Window, ConstrainedSurface>(
            renderer,
            window,
            constrain.loc,
            effective_opacity,
            scale,
            constrain,
            behavior,
        )
        .map(CustomRenderElements::Constrained)
        .collect();

    elements.extend(surfaces);

    if params.should_blur {
        if let Some(engine_lock) = blur_engine {
            let blur_id = window
                .user_data()
                .get_or_insert(|| WindowBlurId(Id::new()))
                .0
                .clone();

            let blur_elem = BlurRenderElement::new(
                blur_id,
                constrain,
                params.corner_radius * (effective_scale as f32),
                engine_lock.clone(),
            );
            elements.push(CustomRenderElements::Blur(blur_elem));
        }
    }

    elements
}
