use crate::application::AnimationTarget;
use crate::domain::{GpuFrame, GpuTransform};
use common::constants::visual::animation::GPU_TARGET_STYLE_PRIORITY;
use common::GPU_TRANSFORM_EPSILON;
use gtk4::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TARGET_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
#[must_use = "the target removes its CSS provider when dropped"]
pub struct GtkGpuTarget {
    widget: gtk4::Widget,
    display: gtk4::gdk::Display,
    provider: gtk4::CssProvider,
    class: String,
    last_transform: GpuTransform,
    last_opacity: Option<f64>,
}

impl GtkGpuTarget {
    pub fn new(widget: impl IsA<gtk4::Widget>) -> Self {
        let widget = widget.upcast::<gtk4::Widget>();
        let display = widget.display();
        let id = NEXT_TARGET_ID.fetch_add(1, Ordering::Relaxed);
        let class = format!("babydra-gpu-target-{id}");
        let provider = gtk4::CssProvider::new();

        widget.add_css_class(&class);
        provider.load_from_data(&base_css(&class));
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            GPU_TARGET_STYLE_PRIORITY,
        );

        Self {
            widget,
            display,
            provider,
            class,
            last_transform: GpuTransform::IDENTITY,
            last_opacity: None,
        }
    }

    #[inline]
    #[must_use]
    pub fn widget(&self) -> &gtk4::Widget {
        &self.widget
    }

    pub fn apply(&mut self, frame: &GpuFrame) {
        let opacity = if frame.opacity.is_nan() {
            0.0
        } else {
            frame.opacity.clamp(0.0, 1.0)
        };
        if self.last_opacity != Some(opacity) {
            self.widget.set_opacity(opacity);
            self.last_opacity = Some(opacity);
        }

        if frame.transform != self.last_transform {
            self.provider
                .load_from_data(&transform_css(&self.class, &frame.transform));
            self.last_transform = frame.transform;
        }
    }
}

impl AnimationTarget for GtkGpuTarget {
    #[inline]
    fn present(&mut self, frame: &GpuFrame) {
        self.apply(frame);
    }

    #[inline]
    fn is_alive(&self) -> bool {
        self.widget.root().is_some()
    }
}

impl Drop for GtkGpuTarget {
    fn drop(&mut self) {
        gtk4::style_context_remove_provider_for_display(&self.display, &self.provider);
        self.widget.remove_css_class(&self.class);
    }
}

fn base_css(class: &str) -> String {
    format!(".{class} {{ transition: none; transform: none; }}")
}

fn transform_css(class: &str, transform: &GpuTransform) -> String {
    if transform.is_identity() {
        return base_css(class);
    }

    let translate_x = clean(transform.translate_x);
    let translate_y = clean(transform.translate_y);
    let scale_x = clean(transform.scale_x);
    let scale_y = clean(transform.scale_y);
    let rotation = clean(transform.rotation);

    format!(
        ".{class} {{ transition: none; transform: \
         translate({translate_x:.4}px, {translate_y:.4}px) \
         rotate({rotation:.4}deg) scale({scale_x:.4}, {scale_y:.4}); }}"
    )
}

fn clean(value: f64) -> f64 {
    if value.is_finite() && value.abs() > GPU_TRANSFORM_EPSILON {
        value
    } else {
        0.0
    }
}
