use super::render::{load_wallpaper_texture, WallpaperWidget};
use animation::gtk::{play, PlayOptions};
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use crate::adapters::inbound::desktop::bridge;
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use crate::domain::desktop::wallpaper::should_apply;
use std::sync::Arc;

#[derive(Clone)]
pub struct WallpaperFreeze {
    _callback: Rc<dyn Fn(bool)>,
}

pub struct WallpaperData {
    pub path: Option<PathBuf>,
    pub texture: Option<gdk::Texture>,
}

pub fn load_wallpaper_data(desktop: &dyn DesktopPort) -> WallpaperData {
    let path = desktop.wallpaper_path();
    let bytes = desktop.wallpaper_bytes(path.as_deref());
    let texture = load_wallpaper_texture(&bytes);
    WallpaperData { path, texture }
}

#[derive(Clone)]
pub struct WallpaperApply {
    apply: Rc<dyn Fn(WallpaperData, u64)>,
}

impl WallpaperApply {
    pub fn apply(&self, data: WallpaperData) {
        (self.apply)(data, 0);
    }
}

fn build_reveal_trigger(widget: &WallpaperWidget, is_animating: &Rc<Cell<bool>>) -> Rc<dyn Fn()> {
    let widget = widget.clone();
    let animating_flag = is_animating.clone();

    Rc::new(move || {
        if animating_flag.get() {
            return;
        }
        animating_flag.set(true);

        let widget_complete = widget.clone();
        let animating_complete = animating_flag.clone();
        let widget_cancel = widget.clone();
        let animating_cancel = animating_flag.clone();
        let animating_guard = animating_flag.clone();
        widget.set_opacity(0.0);
        play(
            widget.upcast_ref::<gtk4::Widget>(),
            crate::domain::motion::wallpaper_fade(),
            PlayOptions::new()
                .on_complete(move || {
                    widget_complete.set_opacity(1.0);
                    animating_complete.set(false);
                })
                .on_cancel(move || {
                    widget_cancel.set_opacity(1.0);
                    animating_cancel.set(false);
                })
                .cancel(move || !animating_guard.get()),
        );
    })
}

fn schedule_wallpaper_reload(
    apply_wallpaper: &Rc<dyn Fn(WallpaperData, u64)>,
    desktop: &Arc<dyn DesktopPort>,
) {
    let reload_apply = apply_wallpaper.clone();
    let request_sequence = Rc::new(Cell::new(0_u64));
    let desktop_for_reload = desktop.clone();
    glib::timeout_add_local(Duration::from_millis(100), move || {
        if bridge::take_reload() {
            let sequence = request_sequence.get() + 1;
            request_sequence.set(sequence);
            let apply = reload_apply.clone();
            let desktop = desktop_for_reload.clone();
            preload::spawn_preload(
                "babydra-wallpaper-reload",
                move || load_wallpaper_data(desktop.as_ref()),
                move |data| apply(data, sequence),
            );
        }
        glib::ControlFlow::Continue
    });
}

pub fn create_wallpaper_w(
    desktop: Arc<dyn DesktopPort>,
) -> (gtk4::Overlay, WallpaperFreeze, WallpaperApply) {
    let container = gtk4::Overlay::new();
    container.set_hexpand(true);
    container.set_vexpand(true);
    container.add_css_class("desktop-wallpaper-container");

    let wallpaper_widget = WallpaperWidget::new();

    let wallpaper_path = Rc::new(RefCell::new(None::<PathBuf>));
    let wallpaper_ready = Rc::new(Cell::new(false));
    let is_animating = Rc::new(Cell::new(false));
    let start_reveal_animation = build_reveal_trigger(&wallpaper_widget, &is_animating);

    let path_for_apply = wallpaper_path;
    let ready_for_apply = wallpaper_ready;
    let animating_for_apply = is_animating;
    let widget_for_apply = wallpaper_widget.clone();
    let applied_sequence = Rc::new(Cell::new(0_u64));

    let apply_wallpaper: Rc<dyn Fn(WallpaperData, u64)> =
        Rc::new(move |data: WallpaperData, sequence: u64| {
            if sequence < applied_sequence.get() {
                return;
            }
            applied_sequence.set(sequence);

            let WallpaperData {
                path: next,
                texture,
            } = data;
            let mut current = path_for_apply.borrow_mut();
            let readiness = if ready_for_apply.get() {
                common::enums::WallpaperReadiness::Ready
            } else {
                common::enums::WallpaperReadiness::Pending
            };
            if !should_apply(readiness, current.as_deref(), next.as_deref()) {
                return;
            }
            let was_ready = ready_for_apply.get();
            *current = next;
            drop(current);

            if was_ready {
                animating_for_apply.set(false);
                widget_for_apply.set_opacity(1.0);
                widget_for_apply.set_wallpaper_texture(texture);
            } else {
                widget_for_apply.set_wallpaper_texture(texture);
                start_reveal_animation();
            }

            ready_for_apply.set(true);
        });

    schedule_wallpaper_reload(&apply_wallpaper, &desktop);

    container.set_child(Some(&wallpaper_widget));
    let widget_freeze = wallpaper_widget.clone();
    let set_frozen = Rc::new(move |should_freeze| {
        let freeze = if should_freeze {
            common::enums::WallpaperFreeze::Frozen
        } else {
            common::enums::WallpaperFreeze::Live
        };
        widget_freeze.set_frozen(freeze);
    });

    (
        container,
        WallpaperFreeze {
            _callback: set_frozen,
        },
        WallpaperApply {
            apply: apply_wallpaper,
        },
    )
}
