use crate::adapters::inbound::compositor::modules::render::elements::ConstrainedSurface;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::modules::shell::switcher::models::geometry::Rect;
use crate::adapters::inbound::compositor::modules::shell::switcher::{
    render::SwitcherLayout, AltTabSwitcher,
};
use smithay::{
    backend::renderer::{
        element::utils::{ConstrainAlign, ConstrainScaleBehavior, CropRenderElement},
        glow::GlowRenderer,
    },
    desktop::{
        space::{constrain_space_element, ConstrainBehavior, ConstrainReference},
        Window,
    },
    utils::{Logical, Physical, Point, Rectangle, Scale, Size},
};

pub(super) fn elements(
    renderer: &mut GlowRenderer,
    switcher: &AltTabSwitcher,
    layout: &SwitcherLayout,
    slide_x: f64,
    scale: Scale<f64>,
) -> Vec<CustomRenderElements> {
    let mut elements = Vec::new();
    if let Some(entry) = switcher.entries.get(layout.selected) {
        let mut preview_rect = layout.preview;
        preview_rect.x += slide_x;
        let crop = Rectangle::<i32, Physical>::new(
            Point::<i32, Physical>::from((
                (preview_rect.x * scale.x).floor() as i32,
                (preview_rect.y * scale.y).floor() as i32,
            )),
            Size::<i32, Physical>::from((
                ((preview_rect.x + preview_rect.width) * scale.x).ceil() as i32
                    - (preview_rect.x * scale.x).floor() as i32,
                ((preview_rect.y + preview_rect.height) * scale.y).ceil() as i32
                    - (preview_rect.y * scale.y).floor() as i32,
            )),
        );

        elements.extend(
            render_window_preview(
                renderer,
                &entry.window,
                preview_rect,
                scale,
                layout.preview_alpha as f32,
                ConstrainScaleBehavior::Zoom,
                ConstrainReference::Geometry,
            )
            .into_iter()
            .filter_map(|preview| {
                CropRenderElement::from_element(preview, scale, crop)
                    .map(CustomRenderElements::DockClipped)
            }),
        );
    }
    elements
}

fn render_window_preview(
    renderer: &mut GlowRenderer,
    window: &Window,
    target_rect: Rect,
    output_scale: Scale<f64>,
    alpha: f32,
    scale_behavior: ConstrainScaleBehavior,
    reference: ConstrainReference,
) -> Vec<ConstrainedSurface> {
    let bbox = window.bbox();
    if bbox.size.w <= 0 || bbox.size.h <= 0 {
        let geo = window.geometry();
        if geo.size.w <= 0 || geo.size.h <= 0 {
            return Vec::new();
        }
    }

    let constrain = Rectangle::<i32, Logical>::new(
        Point::<i32, Logical>::from((target_rect.x.round() as i32, target_rect.y.round() as i32)),
        Size::<i32, Logical>::from((
            (target_rect.width.round() as i32).max(4),
            (target_rect.height.round() as i32).max(4),
        )),
    );

    let location: Point<i32, Logical> = constrain.loc;

    let behavior = ConstrainBehavior {
        reference,
        behavior: scale_behavior,
        align: ConstrainAlign::CENTER,
    };

    constrain_space_element::<GlowRenderer, Window, ConstrainedSurface>(
        renderer,
        window,
        location,
        alpha,
        output_scale,
        constrain,
        behavior,
    )
    .collect()
}
