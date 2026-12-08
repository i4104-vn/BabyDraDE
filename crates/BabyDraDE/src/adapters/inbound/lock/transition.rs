use animation::Easing;
use common::constants::lock::{LOCK_FADE_IN_DURATION, LOCK_FADE_OUT_DURATION};
use gtk4::gdk;
use gtk4::glib;
use gtk4::graphene;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const MAX_FRAME_DELTA_US: i64 = 33_333;
const ENTER_BACKDROP_ZOOM_START: f64 = 1.08;
const ENTER_CARD_SCALE_START: f64 = 0.90;
const ENTER_CARD_OFFSET_Y: f64 = 28.0;
const EXIT_BACKDROP_ZOOM_DELTA: f64 = 0.05;
const EXIT_CARD_SCALE_DELTA: f64 = 0.06;
const EXIT_CARD_OFFSET_Y_DELTA: f64 = -22.0;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct LockBackdropWidget {
        pub(super) texture: RefCell<Option<gdk::Texture>>,
        pub(super) progress: Cell<f64>,
        pub(super) zoom: Cell<f64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LockBackdropWidget {
        const NAME: &'static str = "BabyDraLockBackdropWidget";
        type Type = super::LockBackdropWidget;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for LockBackdropWidget {}

    impl WidgetImpl for LockBackdropWidget {
        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            let progress = self.progress.get().clamp(0.0, 1.0);
            if progress <= 0.001 {
                return;
            }

            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;
            if width <= 0.0 || height <= 0.0 {
                return;
            }

            let full_rect = graphene::Rect::new(0.0, 0.0, width, height);
            let base_bg = gdk::RGBA::new(0.03, 0.035, 0.06, (0.94 * progress) as f32);
            snapshot.append_color(&base_bg, &full_rect);

            if let Some(texture) = self.texture.borrow().as_ref() {
                let tex_w = texture.width() as f32;
                let tex_h = texture.height() as f32;
                let (target_w, target_h, offset_x, offset_y) = if tex_w > 0.0 && tex_h > 0.0 {
                    let scale = (width / tex_w).max(height / tex_h);
                    let tw = tex_w * scale;
                    let th = tex_h * scale;
                    (tw, th, (width - tw) * 0.5, (height - th) * 0.5)
                } else {
                    (width, height, 0.0, 0.0)
                };
                let image_rect = graphene::Rect::new(offset_x, offset_y, target_w, target_h);
                let zoom = self.zoom.get().max(0.1) as f32;

                snapshot.save();
                snapshot.push_opacity(progress);
                if (zoom - 1.0).abs() > 0.0005 {
                    snapshot.translate(&graphene::Point::new(width * 0.5, height * 0.5));
                    snapshot.scale(zoom, zoom);
                    snapshot.translate(&graphene::Point::new(-width * 0.5, -height * 0.5));
                }
                snapshot.append_texture(texture, &image_rect);
                snapshot.pop();
                snapshot.restore();
            }

            let tint = gdk::RGBA::new(0.02, 0.025, 0.05, (0.44 * progress) as f32);
            snapshot.append_color(&tint, &full_rect);
        }
    }

    pub struct LockMotionBox {
        pub(super) opacity: Cell<f64>,
        pub(super) scale: Cell<f64>,
        pub(super) offset_y: Cell<f64>,
    }

    impl Default for LockMotionBox {
        fn default() -> Self {
            Self {
                opacity: Cell::new(1.0),
                scale: Cell::new(1.0),
                offset_y: Cell::new(0.0),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LockMotionBox {
        const NAME: &'static str = "BabyDraLockMotionBox";
        type Type = super::LockMotionBox;
        type ParentType = gtk4::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk4::BinLayout>();
        }
    }

    impl ObjectImpl for LockMotionBox {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for LockMotionBox {
        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            let opacity = self.opacity.get().clamp(0.0, 1.0);
            if opacity <= 0.001 {
                return;
            }

            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;
            if width <= 0.0 || height <= 0.0 {
                return;
            }
            let scale = self.scale.get().max(0.05) as f32;
            let offset_y = self.offset_y.get() as f32;

            snapshot.save();
            snapshot.push_opacity(opacity);
            snapshot.translate(&graphene::Point::new(
                width * 0.5,
                height * 0.5 + offset_y,
            ));
            snapshot.scale(scale, scale);
            snapshot.translate(&graphene::Point::new(-width * 0.5, -height * 0.5));
            if let Some(child) = widget.first_child() {
                widget.snapshot_child(&child, snapshot);
            }
            snapshot.pop();
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct LockBackdropWidget(ObjectSubclass<imp::LockBackdropWidget>)
        @extends gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ConstraintTarget;
}

impl LockBackdropWidget {
    pub(super) fn new() -> Self {
        let obj: Self = glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build();
        obj.imp().zoom.set(ENTER_BACKDROP_ZOOM_START);
        obj
    }

    pub(super) fn set_texture(&self, texture: Option<gdk::Texture>) {
        self.imp().texture.replace(texture);
        self.queue_draw();
    }

    pub(super) fn set_state(&self, progress: f64, zoom: f64) {
        let imp = self.imp();
        imp.progress.set(progress);
        imp.zoom.set(zoom);
        self.queue_draw();
    }

    pub(super) fn state(&self) -> (f64, f64) {
        let imp = self.imp();
        (imp.progress.get(), imp.zoom.get())
    }
}

glib::wrapper! {
    pub struct LockMotionBox(ObjectSubclass<imp::LockMotionBox>)
        @extends gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ConstraintTarget;
}

impl LockMotionBox {
    pub(super) fn new(child: &impl IsA<gtk4::Widget>) -> Self {
        let obj: Self = glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build();
        child.as_ref().set_parent(&obj);
        obj
    }

    pub(super) fn set_motion(&self, opacity: f64, scale: f64, offset_y: f64) {
        let imp = self.imp();
        imp.opacity.set(opacity);
        imp.scale.set(scale);
        imp.offset_y.set(offset_y);
        self.queue_draw();
    }

    pub(super) fn motion(&self) -> (f64, f64, f64) {
        let imp = self.imp();
        (imp.opacity.get(), imp.scale.get(), imp.offset_y.get())
    }
}

#[derive(Clone)]
pub(super) struct LockTransition {
    pub(super) backdrop: LockBackdropWidget,
    pub(super) motion_box: LockMotionBox,
    pub(super) generation: Rc<Cell<u64>>,
}

impl LockTransition {
    pub(super) fn new(backdrop: LockBackdropWidget, motion_box: LockMotionBox) -> Self {
        backdrop.set_state(0.0, ENTER_BACKDROP_ZOOM_START);
        motion_box.set_motion(0.0, ENTER_CARD_SCALE_START, ENTER_CARD_OFFSET_Y);
        Self {
            backdrop,
            motion_box,
            generation: Rc::new(Cell::new(0)),
        }
    }

    pub(super) fn show_immediately(&self) {
        self.backdrop.set_state(1.0, 1.0);
        self.motion_box.set_motion(1.0, 1.0, 0.0);
    }
}

pub(super) fn animate_lock_enter(transition: LockTransition) {
    let token = transition.generation.get().wrapping_add(1);
    transition.generation.set(token);

    let backdrop = transition.backdrop.clone();
    let motion_box = transition.motion_box.clone();
    let generation = transition.generation.clone();

    run_clamped_animation(
        transition.backdrop.upcast_ref(),
        LOCK_FADE_IN_DURATION,
        move || generation.get() != token,
        move |t| {
            let bg_eased = Easing::EaseOutQuart.apply(t);
            let bg_zoom = ENTER_BACKDROP_ZOOM_START - (ENTER_BACKDROP_ZOOM_START - 1.0) * bg_eased;
            backdrop.set_state(bg_eased, bg_zoom);

            let card_t = ((t - 0.08) / 0.92).clamp(0.0, 1.0);
            let card_eased = Easing::EaseOutCubic.apply(card_t);
            let card_scale =
                ENTER_CARD_SCALE_START + (1.0 - ENTER_CARD_SCALE_START) * card_eased;
            let card_offset = ENTER_CARD_OFFSET_Y * (1.0 - card_eased);
            motion_box.set_motion(card_eased, card_scale, card_offset);
        },
        || {},
    );
}

pub(super) fn reverse_lock_transition(
    transitions: Vec<LockTransition>,
    on_complete: Rc<dyn Fn()>,
) {
    if transitions.is_empty() {
        on_complete();
        return;
    }

    let remaining = Rc::new(Cell::new(transitions.len()));
    for transition in transitions {
        let token = transition.generation.get().wrapping_add(1);
        transition.generation.set(token);

        let (start_bg, start_zoom) = transition.backdrop.state();
        let (start_op, start_scale, start_offset_y) = transition.motion_box.motion();

        let backdrop = transition.backdrop.clone();
        let motion_box = transition.motion_box.clone();
        let generation = transition.generation.clone();

        let remaining = remaining.clone();
        let on_complete = on_complete.clone();
        let done = move || {
            let left = remaining.get().saturating_sub(1);
            remaining.set(left);
            if left == 0 {
                on_complete();
            }
        };

        run_clamped_animation(
            transition.backdrop.upcast_ref(),
            LOCK_FADE_OUT_DURATION,
            move || generation.get() != token,
            move |t| {
                let bg_eased = Easing::EaseInOutCubic.apply(t);
                backdrop.set_state(
                    start_bg * (1.0 - bg_eased),
                    start_zoom + EXIT_BACKDROP_ZOOM_DELTA * bg_eased,
                );

                let card_t = (t / 0.78).clamp(0.0, 1.0);
                let card_eased = Easing::EaseInCubic.apply(card_t);
                motion_box.set_motion(
                    start_op * (1.0 - card_eased),
                    start_scale - EXIT_CARD_SCALE_DELTA * card_eased,
                    start_offset_y + EXIT_CARD_OFFSET_Y_DELTA * card_eased,
                );
            },
            done,
        );
    }
}

fn run_clamped_animation<C, F, D>(
    widget: &gtk4::Widget,
    duration: Duration,
    is_cancelled: C,
    on_frame: F,
    on_complete: D,
) where
    C: Fn() -> bool + 'static,
    F: Fn(f64) + 'static,
    D: FnOnce() + 'static,
{
    let duration_us = duration.as_micros().max(1) as i64;
    let last_frame = Cell::new(0i64);
    let elapsed_us = Cell::new(0i64);
    let on_complete = RefCell::new(Some(on_complete));

    widget.add_tick_callback(move |w, clock| {
        if is_cancelled() {
            return glib::ControlFlow::Break;
        }
        if !w.is_mapped() {
            last_frame.set(0);
            return glib::ControlFlow::Continue;
        }

        let now = clock.frame_time();
        let prev = last_frame.get();
        last_frame.set(now);

        if prev == 0 {
            on_frame(0.0);
            return glib::ControlFlow::Continue;
        }

        let dt = (now - prev).clamp(0, MAX_FRAME_DELTA_US);
        let next_elapsed = (elapsed_us.get() + dt).min(duration_us);
        elapsed_us.set(next_elapsed);

        let progress = (next_elapsed as f64 / duration_us as f64).clamp(0.0, 1.0);
        on_frame(progress);

        if progress >= 1.0 {
            if let Some(callback) = on_complete.borrow_mut().take() {
                callback();
            }
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}
