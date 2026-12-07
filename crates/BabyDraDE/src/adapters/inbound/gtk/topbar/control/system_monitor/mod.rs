mod render;
use crate::adapters::inbound::gtk::topbar::island::poller::spawn_poller;
use cairo::Context;
use gtk4::prelude::*;
use services::system::{MonitorReader, MonitorSnapshot};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;

fn rounded_bar(cr: &Context, x: f64, y: f64, width: f64, height: f64) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let radius = (height / 2.0).min(width / 2.0);
    cr.new_sub_path();
    cr.arc(x + width - radius, y + radius, radius, -FRAC_PI_2, 0.0);
    cr.arc(
        x + width - radius,
        y + height - radius,
        radius,
        0.0,
        FRAC_PI_2,
    );
    cr.arc(
        x + radius,
        y + height - radius,
        radius,
        FRAC_PI_2,
        std::f64::consts::PI,
    );
    cr.arc(
        x + radius,
        y + radius,
        radius,
        std::f64::consts::PI,
        3.0 * FRAC_PI_2,
    );
    cr.close_path();
}

pub fn create_monitor_icon(initial: MonitorSnapshot) -> gtk4::DrawingArea {
    let icon = gtk4::DrawingArea::new();
    icon.add_css_class("status-icon");
    icon.set_content_width(20);
    icon.set_content_height(16);
    icon.set_size_request(20, 16);

    let (popover, cpu_chart, ram_chart, gpu_chart, cpu_label, ram_label, ram_detail, gpu_label) =
        render::build_sys_monitor(icon.upcast_ref::<gtk4::Widget>());

    let cpu_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.cpu_percent; 30])));
    let ram_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.ram_percent; 30])));
    let gpu_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.gpu_percent; 30])));

    render::setup_chart_draw(&cpu_chart, cpu_history.clone(), "#3b82f6");
    render::setup_chart_draw(&ram_chart, ram_history.clone(), "#a855f7");
    render::setup_chart_draw(&gpu_chart, gpu_history.clone(), "#10b981");

    let values = Rc::new(RefCell::new((initial.cpu_percent, initial.ram_percent)));
    let draw_values = values.clone();
    icon.set_draw_func(move |_, cr, width, height| {
        let w = width as f64;
        let h = height as f64;
        let bar_h = 4.0;
        let gap = 3.0;
        let top = (h - (2.0 * bar_h + gap)) / 2.0;
        let (cpu, ram) = *draw_values.borrow();
        for (index, (value, red, green, blue)) in
            [(cpu, 0.133, 0.773, 0.369), (ram, 0.961, 0.620, 0.043)]
                .into_iter()
                .enumerate()
        {
            let y = top + index as f64 * (bar_h + gap);
            rounded_bar(cr, 0.0, y, w, bar_h);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
            let _ = cr.fill();
            let filled = (value / 100.0).clamp(0.0, 1.0) * w;
            if filled > 0.0 {
                rounded_bar(cr, 0.0, y, filled, bar_h);
                cr.set_source_rgb(red, green, blue);
                let _ = cr.fill();
            }
        }
    });

    let reader = Mutex::new(None::<MonitorReader>);
    let icon_loop = icon.clone();
    let popover_loop = popover.clone();
    let cpu_chart_loop = cpu_chart.clone();
    let ram_chart_loop = ram_chart.clone();
    let gpu_chart_loop = gpu_chart.clone();
    let cpu_hist_loop = cpu_history.clone();
    let ram_hist_loop = ram_history.clone();
    let gpu_hist_loop = gpu_history.clone();

    spawn_poller(
        "status-system-monitor",
        Duration::from_secs(1),
        move || {
            let mut guard = reader
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.get_or_insert_with(MonitorReader::new).read()
        },
        move |snapshot: MonitorSnapshot| {
            let prev = *values.borrow();
            let icon_changed = (prev.0 - snapshot.cpu_percent).abs() >= 0.5
                || (prev.1 - snapshot.ram_percent).abs() >= 0.5;
            *values.borrow_mut() = (snapshot.cpu_percent, snapshot.ram_percent);
            if icon_changed {
                icon_loop.queue_draw();
            }

            let visible = popover_loop.is_visible();
            if visible {
                cpu_label.set_text(&format!("CPU Usage: {:.1}%", snapshot.cpu_percent));
                ram_label.set_text(&format!("RAM Usage: {:.1}%", snapshot.ram_percent));
                ram_detail.set_text(&format!(
                    "{:.2} GB / {:.2} GB",
                    snapshot.ram_used_gb, snapshot.ram_total_gb
                ));
                gpu_label.set_text(&format!("GPU Usage: {:.1}%", snapshot.gpu_percent));
            }

            for (hist, chart, value) in [
                (&cpu_hist_loop, &cpu_chart_loop, snapshot.cpu_percent),
                (&ram_hist_loop, &ram_chart_loop, snapshot.ram_percent),
                (&gpu_hist_loop, &gpu_chart_loop, snapshot.gpu_percent),
            ] {
                let mut hist = hist.borrow_mut();
                hist.pop_front();
                hist.push_back(value);
                if visible {
                    chart.queue_draw();
                }
            }
        },
    );

    let cpu_hover = cpu_chart.clone();
    let ram_hover = ram_chart.clone();
    let gpu_hover = gpu_chart.clone();
    let pop_enter = popover.clone();
    let motion = gtk4::EventControllerMotion::new();
    motion.connect_enter(move |_, _, _| {
        cpu_hover.queue_draw();
        ram_hover.queue_draw();
        gpu_hover.queue_draw();
        crate::adapters::inbound::gtk::topbar::overlay::dismiss_all();
        pop_enter.popup();
    });
    let pop_leave = popover.clone();
    motion.connect_leave(move |_| pop_leave.popdown());
    icon.add_controller(motion);

    icon
}
