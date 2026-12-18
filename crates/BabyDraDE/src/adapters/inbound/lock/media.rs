use crate::adapters::inbound::preload;
use crate::adapters::outbound::island::media;
use common::constants::lock::{LOCK_ART_REVOLUTION, LOCK_ART_TICK_INTERVAL, LOCK_AVATAR_SIZE};
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;
use ui_kit::drawing::crop_circle;

pub(super) struct MediaArt {
    pub(super) area: gtk4::DrawingArea,
    pixbuf: Rc<RefCell<Option<Pixbuf>>>,
    playing: Rc<Cell<bool>>,
    current_url: Rc<RefCell<String>>,
}

fn next_angle(angle: f64, dt_secs: f64) -> f64 {
    if dt_secs <= 0.0 {
        return angle;
    }
    let advances = std::f64::consts::TAU * dt_secs / LOCK_ART_REVOLUTION.as_secs_f64();
    (angle + advances).rem_euclid(std::f64::consts::TAU)
}

fn draw_disc(ctx: &gtk4::cairo::Context, size: f64) {
    ctx.set_source_rgb(0.13, 0.13, 0.16);
    ctx.arc(0.0, 0.0, size / 2.0, 0.0, std::f64::consts::TAU);
    let _ = ctx.fill();
    ctx.set_source_rgba(1.0, 1.0, 1.0, 0.10);
    for groove in [0.34, 0.46, 0.58, 0.70, 0.82, 0.94] {
        ctx.arc(0.0, 0.0, size / 2.0 * groove, 0.0, std::f64::consts::TAU);
        ctx.set_line_width(1.0);
        let _ = ctx.stroke();
    }
}

fn draw_art(
    ctx: &gtk4::cairo::Context,
    width: i32,
    height: i32,
    pixbuf: Option<&Pixbuf>,
    angle: f64,
) {
    let size = width.min(height) as f64;
    if size <= 0.0 {
        return;
    }
    let center_x = width as f64 / 2.0;
    let center_y = height as f64 / 2.0;

    let _ = ctx.save();
    ctx.arc(center_x, center_y, size / 2.0, 0.0, std::f64::consts::TAU);
    ctx.clip();
    ctx.translate(center_x, center_y);
    ctx.rotate(angle);

    match pixbuf {
        Some(pixbuf) => {
            let pixbuf_width = pixbuf.width().max(1) as f64;
            let pixbuf_height = pixbuf.height().max(1) as f64;
            ctx.scale(size / pixbuf_width, size / pixbuf_height);
            ctx.set_source_pixbuf(pixbuf, -pixbuf_width / 2.0, -pixbuf_height / 2.0);
            let _ = ctx.paint();
        }
        None => draw_disc(ctx, size),
    }

    ctx.set_source_rgba(0.39, 0.40, 0.95, 0.92);
    ctx.arc(0.0, 0.0, size * 0.16, 0.0, std::f64::consts::TAU);
    let _ = ctx.fill();
    ctx.set_source_rgba(1.0, 1.0, 1.0, 0.85);
    ctx.arc(size * 0.11, 0.0, size * 0.025, 0.0, std::f64::consts::TAU);
    let _ = ctx.fill();

    let _ = ctx.restore();

    ctx.set_source_rgba(0.07, 0.07, 0.09, 1.0);
    ctx.arc(center_x, center_y, size * 0.045, 0.0, std::f64::consts::TAU);
    let _ = ctx.fill();
    ctx.set_source_rgba(1.0, 1.0, 1.0, 0.30);
    ctx.set_line_width(2.0);
    ctx.arc(
        center_x,
        center_y,
        size / 2.0 - 1.0,
        0.0,
        std::f64::consts::TAU,
    );
    let _ = ctx.stroke();
}

fn setup_rotation_tick(area: gtk4::DrawingArea, angle: Rc<Cell<f64>>, playing: Rc<Cell<bool>>) {
    let mut last_tick = Instant::now();
    glib::timeout_add_local(LOCK_ART_TICK_INTERVAL, move || {
        if area.root().is_none() {
            return glib::ControlFlow::Break;
        }
        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64();
        last_tick = now;
        if playing.get() {
            angle.set(next_angle(angle.get(), dt));
            area.queue_draw();
        }
        glib::ControlFlow::Continue
    });
}

pub(super) fn build_art_area() -> Rc<MediaArt> {
    let area = gtk4::DrawingArea::new();
    area.set_size_request(LOCK_AVATAR_SIZE, LOCK_AVATAR_SIZE);
    area.set_halign(gtk4::Align::Center);
    area.set_valign(gtk4::Align::Center);
    area.set_can_focus(false);

    let pixbuf: Rc<RefCell<Option<Pixbuf>>> = Rc::new(RefCell::new(None));
    let angle = Rc::new(Cell::new(0.0));
    let playing = Rc::new(Cell::new(false));

    let draw_pixbuf = pixbuf.clone();
    let draw_angle = angle.clone();
    area.set_draw_func(move |_, ctx, width, height| {
        let borrowed = draw_pixbuf.borrow();
        draw_art(ctx, width, height, borrowed.as_ref(), draw_angle.get());
    });

    setup_rotation_tick(area.clone(), angle.clone(), playing.clone());

    Rc::new(MediaArt {
        area,
        pixbuf,
        playing,
        current_url: Rc::new(RefCell::new(String::new())),
    })
}

impl MediaArt {
    pub(super) fn set_playing(&self, playing: bool) {
        self.playing.set(playing);
        if !playing {
            self.area.queue_draw();
        }
    }

    pub(super) fn load_artwork(self: &Rc<Self>, url: &str) {
        if *self.current_url.borrow() == url {
            return;
        }
        if url.is_empty() {
            self.current_url.borrow_mut().clear();
            self.pixbuf.borrow_mut().take();
            self.area.queue_draw();
            return;
        }
        *self.current_url.borrow_mut() = url.to_string();

        let art = Rc::clone(self);
        let url = url.to_string();
        preload::spawn_preload(
            "babydra-lock-media-art",
            move || (url.clone(), media::artwork(&url)),
            move |(loaded_url, bytes)| {
                if *art.current_url.borrow() != loaded_url {
                    return;
                }
                let cropped = bytes
                    .filter(|values| !values.is_empty())
                    .and_then(|values| crop_circle(&values, LOCK_AVATAR_SIZE * 2));
                *art.pixbuf.borrow_mut() = cropped;
                art.area.queue_draw();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn rotation_advances_and_wraps() {
        assert_eq!(next_angle(1.0, 0.0), 1.0);
        let quarter_secs = LOCK_ART_REVOLUTION.as_secs_f64() / 4.0;
        let quarter = next_angle(0.0, quarter_secs);
        assert!((quarter - TAU / 4.0).abs() < 1e-9);
        let wrapped = next_angle(TAU - 0.1, quarter_secs);
        assert!((0.0..TAU).contains(&wrapped));
    }
}
