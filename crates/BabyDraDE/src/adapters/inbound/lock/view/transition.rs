use animation::gtk::{play_all, AnimationGeneration, GpuLayerBox, PlayOptions};
use animation::{LockPose, LockScreenMotion, SlotId};
use common::constants::lock::LOCK_BACKDROP_WIDGET_NAME;
use gtk4::gdk;
use gtk4::glib;
use gtk4::graphene;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct LockBackdropWidget {
        pub(super) texture: RefCell<Option<gdk::Texture>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LockBackdropWidget {
        const NAME: &'static str = LOCK_BACKDROP_WIDGET_NAME;
        type Type = super::LockBackdropWidget;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for LockBackdropWidget {}

    impl WidgetImpl for LockBackdropWidget {
        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;
            if width <= 0.0 || height <= 0.0 {
                return;
            }

            let full_rect = graphene::Rect::new(0.0, 0.0, width, height);
            let base_bg = gdk::RGBA::new(0.03, 0.035, 0.06, 0.94);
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
                snapshot.append_texture(texture, &image_rect);
            }

            let tint = gdk::RGBA::new(0.02, 0.025, 0.05, 0.44);
            snapshot.append_color(&tint, &full_rect);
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
        obj
    }

    pub(super) fn set_texture(&self, texture: Option<gdk::Texture>) {
        self.imp().texture.replace(texture);
        self.queue_draw();
    }
}

pub(super) fn create_motion_box(child: &impl IsA<gtk4::Widget>) -> GpuLayerBox {
    let layer = GpuLayerBox::new(child);
    layer.set_hexpand(true);
    layer.set_vexpand(true);
    layer
}

#[derive(Clone)]
pub(in crate::adapters::inbound::lock) struct LockTransition {
    pub(super) backdrop: LockBackdropWidget,
    pub(super) motion_box: GpuLayerBox,
    pub(super) generation: AnimationGeneration,
    pub(super) effect: Rc<RefCell<Option<LockScreenMotion>>>,
}

impl LockTransition {
    pub(super) fn new(backdrop: LockBackdropWidget, motion_box: GpuLayerBox) -> Self {
        Self {
            backdrop,
            motion_box,
            generation: AnimationGeneration::new(),
            effect: Rc::new(RefCell::new(None)),
        }
    }

    pub(super) fn show_immediately(&self) {
        self.backdrop.set_opacity(1.0);
        self.motion_box.set_opacity(1.0);
        self.effect.replace(None);
    }
}

pub(super) fn animate_lock_enter(transition: LockTransition) {
    let guard = transition.generation.begin();
    let now = Instant::now();
    let motion = LockScreenMotion::entering_at(now);
    transition.effect.replace(Some(motion));

    play_all(
        crate::domain::motion::lock_enter(),
        [
            (
                SlotId::BACKDROP,
                transition.backdrop.clone().upcast::<gtk4::Widget>(),
            ),
            (
                SlotId::CARD,
                transition.motion_box.clone().upcast::<gtk4::Widget>(),
            ),
        ],
        PlayOptions::new().cancel(guard),
    );
}

pub(in crate::adapters::inbound::lock) fn reverse_lock_transition(
    transitions: Vec<LockTransition>,
    on_complete: Rc<dyn Fn()>,
) {
    if transitions.is_empty() {
        on_complete();
        return;
    }

    let remaining = Rc::new(Cell::new(transitions.len()));
    for transition in transitions {
        let guard = transition.generation.begin();

        let start_frame = transition
            .effect
            .borrow()
            .as_ref()
            .map(|motion| motion.frame())
            .unwrap_or_else(LockPose::visible);
        let motion = LockScreenMotion::exiting_from_at(start_frame, Instant::now());
        transition.effect.replace(Some(motion));

        let remaining = remaining.clone();
        let on_complete = on_complete.clone();
        let done = move || {
            let left = remaining.get().saturating_sub(1);
            remaining.set(left);
            if left == 0 {
                on_complete();
            }
        };

        play_all(
            crate::domain::motion::lock_exit(start_frame),
            [
                (
                    SlotId::BACKDROP,
                    transition.backdrop.clone().upcast::<gtk4::Widget>(),
                ),
                (
                    SlotId::CARD,
                    transition.motion_box.clone().upcast::<gtk4::Widget>(),
                ),
            ],
            PlayOptions::new().on_complete(done).cancel(guard),
        );
    }
}
