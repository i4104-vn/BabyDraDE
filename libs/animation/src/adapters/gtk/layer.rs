use crate::domain::GpuFrame;
use common::GPU_TRANSFORM_EPSILON;
use gtk4::glib;
use gtk4::graphene;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::Cell;

mod imp {
    use super::*;

    pub struct GpuLayerBox {
        pub(super) frame: Cell<GpuFrame>,
    }

    impl Default for GpuLayerBox {
        fn default() -> Self {
            Self {
                frame: Cell::new(GpuFrame::default()),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GpuLayerBox {
        const NAME: &'static str = "BabyDraGpuLayerBox";
        type Type = super::GpuLayerBox;
        type ParentType = gtk4::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk4::BinLayout>();
        }
    }

    impl ObjectImpl for GpuLayerBox {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for GpuLayerBox {
        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            let widget = self.obj();
            let Some(child) = widget.first_child() else {
                return;
            };

            let frame = self.frame.get();
            let opacity = if frame.opacity.is_nan() {
                0.0
            } else {
                frame.opacity.clamp(0.0, 1.0)
            };
            if opacity <= 0.0 {
                return;
            }

            if opacity < 1.0 {
                snapshot.push_opacity(opacity);
            }

            let transform = &frame.transform;
            if transform.is_identity() {
                widget.snapshot_child(&child, snapshot);
            } else {
                let cx = widget.width() as f32 * 0.5;
                let cy = widget.height() as f32 * 0.5;
                snapshot.save();
                snapshot.translate(&graphene::Point::new(
                    cx + transform.translate_x as f32,
                    cy + transform.translate_y as f32,
                ));
                if transform.rotation.abs() > GPU_TRANSFORM_EPSILON {
                    snapshot.rotate(transform.rotation as f32);
                }
                if (transform.scale_x - 1.0).abs() > GPU_TRANSFORM_EPSILON
                    || (transform.scale_y - 1.0).abs() > GPU_TRANSFORM_EPSILON
                {
                    snapshot.scale(transform.scale_x as f32, transform.scale_y as f32);
                }
                snapshot.translate(&graphene::Point::new(-cx, -cy));
                widget.snapshot_child(&child, snapshot);
                snapshot.restore();
            }

            if opacity < 1.0 {
                snapshot.pop();
            }
        }
    }
}

glib::wrapper! {
    pub struct GpuLayerBox(ObjectSubclass<imp::GpuLayerBox>)
        @extends gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ConstraintTarget;
}

impl GpuLayerBox {
    pub fn new(child: &impl IsA<gtk4::Widget>) -> Self {
        let obj: Self = glib::Object::builder().build();
        child.as_ref().set_parent(&obj);
        obj
    }

    pub fn set_frame(&self, frame: GpuFrame) {
        let imp = self.imp();
        if imp.frame.get() != frame {
            imp.frame.set(frame);
            self.queue_draw();
        }
    }

    #[must_use = "a sampled frame must be presented or inspected"]
    pub fn frame(&self) -> GpuFrame {
        self.imp().frame.get()
    }

    pub fn reset_frame(&self) {
        self.set_frame(GpuFrame::default());
    }
}
