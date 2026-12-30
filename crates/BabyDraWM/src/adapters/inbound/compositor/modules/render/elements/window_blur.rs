use super::{CustomRenderElements, WindowBlurId};
use crate::adapters::inbound::compositor::modules::blur::{BlurEngine, BlurRenderElement};
use common::TITLEBAR_HEIGHT;
use smithay::{
    backend::renderer::element::Id,
    desktop::Window,
    reexports::wayland_protocols::xdg::{
        decoration::zv1::server::zxdg_toplevel_decoration_v1, shell::server::xdg_toplevel,
    },
    utils::{Logical, Point, Rectangle, Size},
};
use std::sync::{Arc, Mutex};

pub(super) fn build_window_blur_element(
    window: &Window,
    location: Point<i32, Logical>,
    corner_radius: f32,
    engine_lock: &Arc<Mutex<BlurEngine>>,
) -> CustomRenderElements {
    let bbox = window.bbox();
    let geo = window.geometry();
    let blur_size = if geo.size.w > 0 && geo.size.h > 0 {
        geo.size
    } else {
        bbox.size
    };
    let blur_loc = if geo.size.w > 0 && geo.size.h > 0 {
        location
    } else {
        location + bbox.loc
    };

    let has_floating_server_titlebar = window.toplevel().is_some_and(|toplevel| {
        let state = toplevel.current_state();
        state.decoration_mode == Some(zxdg_toplevel_decoration_v1::Mode::ServerSide)
            && !state.states.contains(xdg_toplevel::State::Maximized)
            && !state.states.contains(xdg_toplevel::State::Fullscreen)
    });

    let blur_area = if has_floating_server_titlebar {
        Rectangle::new(
            blur_loc - Point::from((0, TITLEBAR_HEIGHT)),
            blur_size + Size::from((0, TITLEBAR_HEIGHT)),
        )
    } else {
        Rectangle::new(blur_loc, blur_size)
    };

    let blur_id = window
        .user_data()
        .get_or_insert(|| WindowBlurId(Id::new()))
        .0
        .clone();

    CustomRenderElements::Blur(BlurRenderElement::new(
        blur_id,
        blur_area,
        corner_radius,
        engine_lock.clone(),
    ))
}
