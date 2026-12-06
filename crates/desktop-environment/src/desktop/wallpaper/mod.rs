pub mod render;
use animation::Easing;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use render::WallpaperWidget;
use services::wallpaper::get_wallpaper;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const REVEAL_DURATION_US: i64 = 500_000;

#[derive(Clone)]
pub struct WallpaperFreeze(Rc<dyn Fn(bool)>);

impl WallpaperFreeze {
    pub fn set(&self, frozen: bool) {
        (self.0)(frozen);
    }
}

/// Wallpaper data loaded off the main thread.
pub struct WallpaperData {
    pub path: Option<PathBuf>,
    pub texture: Option<gdk::Texture>,
}

pub fn load_wallpaper_data() -> WallpaperData {
    let path = get_wallpaper();
    let texture = render::load_wallpaper_texture(path.as_deref());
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

fn needs_apply(ready: bool, current: &Option<PathBuf>, next: &Option<PathBuf>) -> bool {
    !ready || current != next
}

pub fn create_wallpaper_w() -> (gtk4::Overlay, WallpaperFreeze, WallpaperApply) {
    let container = gtk4::Overlay::new();
    container.set_hexpand(true);
    container.set_vexpand(true);
    container.add_css_class("desktop-wallpaper-container");

    let wallpaper_widget = WallpaperWidget::new();

    let reveal_progress = Rc::new(Cell::new(0.0_f64));
    let wallpaper_path = Rc::new(RefCell::new(None::<PathBuf>));
    let wallpaper_ready = Rc::new(Cell::new(false));
    let is_animating = Rc::new(Cell::new(false));

    let widget_tick = wallpaper_widget.clone();
    let is_animating_for_tick = is_animating.clone();
    let progress_for_tick = reveal_progress.clone();

    let start_reveal_animation: Rc<dyn Fn()> = {
        let widget = widget_tick;
        let progress_cell = progress_for_tick;
        let animating_flag = is_animating_for_tick;

        Rc::new(move || {
            if animating_flag.get() {
                return;
            }
            animating_flag.set(true);

            let widget_inner = widget.clone();
            let progress_inner = progress_cell.clone();
            let animating_inner = animating_flag.clone();
            let start_time = Cell::new(0_i64);

            widget.add_tick_callback(move |_, clock| {
                if !animating_inner.get() {
                    return glib::ControlFlow::Break;
                }
                let now = clock.frame_time();
                if start_time.get() == 0 {
                    start_time.set(now);
                }
                let elapsed_us = now - start_time.get();
                if elapsed_us >= REVEAL_DURATION_US {
                    progress_inner.set(1.0);
                    widget_inner.set_progress(1.0);
                    animating_inner.set(false);
                    return glib::ControlFlow::Break;
                }
                let t = (elapsed_us as f64 / REVEAL_DURATION_US as f64).clamp(0.0, 1.0);
                let current_val = Easing::EaseOutCubic.apply(t);
                progress_inner.set(current_val);
                widget_inner.set_progress(current_val);
                glib::ControlFlow::Continue
            });
        })
    };

    let path_for_apply = wallpaper_path;
    let ready_for_apply = wallpaper_ready;
    let progress_for_apply = reveal_progress;
    let animating_for_apply = is_animating;
    let widget_for_apply = wallpaper_widget.clone();
    let start_animation_apply = start_reveal_animation;
    let applied_sequence = Rc::new(Cell::new(0_u64));

    let apply_wallpaper = Rc::new(move |data: WallpaperData, sequence: u64| {
        if sequence < applied_sequence.get() {
            return;
        }
        applied_sequence.set(sequence);

        let WallpaperData {
            path: next,
            texture,
        } = data;
        let mut current = path_for_apply.borrow_mut();
        if !needs_apply(ready_for_apply.get(), &current, &next) {
            return;
        }
        let was_ready = ready_for_apply.get();
        *current = next;
        drop(current);

        if was_ready {
            animating_for_apply.set(false);
            widget_for_apply.set_center(None);
            progress_for_apply.set(1.0);
            widget_for_apply.set_progress(1.0);
            widget_for_apply.set_wallpaper_texture(texture);
        } else {
            let width = widget_for_apply.width().max(1920) as f64;
            let height = widget_for_apply.height().max(1080) as f64;
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1);
            let x = (seed % width as u64) as f64;
            let y = (seed.rotate_left(17) % height as u64) as f64;

            progress_for_apply.set(0.0);
            widget_for_apply.prepare_reveal(texture, Some((x, y)));
            start_animation_apply();
        }

        ready_for_apply.set(true);
    });

    let reload_apply = apply_wallpaper.clone();
    let request_sequence = Rc::new(Cell::new(0_u64));
    glib::timeout_add_local(Duration::from_millis(100), move || {
        if crate::desktop::bridge::take_reload() {
            let sequence = request_sequence.get() + 1;
            request_sequence.set(sequence);
            let apply = reload_apply.clone();
            crate::startup::spawn_preload(
                "babydra-wallpaper-reload",
                load_wallpaper_data,
                move |data| apply(data, sequence),
            );
        }
        glib::ControlFlow::Continue
    });

    container.set_child(Some(&wallpaper_widget));

    let widget_freeze = wallpaper_widget.clone();
    let set_frozen = Rc::new(move |should_freeze| {
        widget_freeze.set_frozen(should_freeze);
    });

    (
        container,
        WallpaperFreeze(set_frozen),
        WallpaperApply {
            apply: apply_wallpaper,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_apply_when_first_load_without_configured_path() {
        assert!(needs_apply(false, &None, &None));
    }

    #[test]
    fn should_skip_when_config_path_is_unchanged() {
        let path = Some(PathBuf::from("/home/user/.babydra/wallpaper/a.png"));
        assert!(!needs_apply(true, &path, &path));
    }

    #[test]
    fn should_apply_when_config_path_changed() {
        let old = Some(PathBuf::from("/home/user/.babydra/wallpaper/a.png"));
        let new = Some(PathBuf::from("/home/user/.babydra/wallpaper/b.png"));
        assert!(needs_apply(true, &old, &new));
    }
}
