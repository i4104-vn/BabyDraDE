use cairo::Context;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;
use ui_kit::drawing::draw_metric_chart;
use ui_kit::overlay::popover::{TooltipAlign, TooltipPopover};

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

pub(super) fn attach_icon_draw(icon: &gtk4::DrawingArea, values: &Rc<RefCell<(f64, f64)>>) {
    let draw_values = values.clone();
    icon.set_draw_func(move |_, cr, width, height| {
        let w = f64::from(width);
        let h = f64::from(height);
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
}

pub fn build_sys_monitor(
    parent: &gtk4::Widget,
) -> (
    TooltipPopover,
    gtk4::DrawingArea,
    gtk4::DrawingArea,
    gtk4::DrawingArea,
    gtk4::Label,
    gtk4::Label,
    gtk4::Label,
    gtk4::Label,
) {
    let tooltip =
        TooltipPopover::with_align(parent, gtk4::PositionType::Bottom, TooltipAlign::Center);
    tooltip.popover.add_css_class("sys-monitor-popover");

    let popover_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    popover_box.set_size_request(230, -1);

    let popover_title = gtk4::Label::new(Some("System Resources"));
    popover_title.add_css_class("status-popover-header");
    popover_title.set_xalign(0.0);

    let cpu_label = gtk4::Label::new(Some("CPU Usage: 0.0%"));
    cpu_label.set_xalign(0.0);
    cpu_label.add_css_class("tile-subtitle");

    let cpu_chart = gtk4::DrawingArea::new();
    cpu_chart.set_size_request(230, 52);
    cpu_chart.add_css_class("sys-chart");

    let ram_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let ram_label = gtk4::Label::new(Some("RAM Usage: 0.0%"));
    ram_label.set_xalign(0.0);
    ram_label.set_hexpand(true);
    ram_label.set_halign(gtk4::Align::Start);
    ram_label.add_css_class("tile-subtitle");

    let ram_detail = gtk4::Label::new(Some("0.0 GB / 0.0 GB"));
    ram_detail.set_xalign(1.0);
    ram_detail.set_halign(gtk4::Align::End);
    ram_detail.add_css_class("control-square-label");
    ram_detail.set_opacity(0.7);

    ram_header.append(&ram_label);
    ram_header.append(&ram_detail);

    let ram_chart = gtk4::DrawingArea::new();
    ram_chart.set_size_request(230, 52);
    ram_chart.add_css_class("sys-chart");

    let gpu_label = gtk4::Label::new(Some("GPU Usage: 0.0%"));
    gpu_label.set_xalign(0.0);
    gpu_label.add_css_class("tile-subtitle");

    let gpu_chart = gtk4::DrawingArea::new();
    gpu_chart.set_size_request(230, 52);
    gpu_chart.add_css_class("sys-chart");

    popover_box.append(&popover_title);
    popover_box.append(&cpu_label);
    popover_box.append(&cpu_chart);
    popover_box.append(&ram_header);
    popover_box.append(&ram_chart);
    popover_box.append(&gpu_label);
    popover_box.append(&gpu_chart);

    tooltip.popover.set_child(Some(&popover_box));

    (
        tooltip, cpu_chart, ram_chart, gpu_chart, cpu_label, ram_label, ram_detail, gpu_label,
    )
}

pub fn setup_chart_draw(
    chart: &gtk4::DrawingArea,
    history: Rc<RefCell<VecDeque<f64>>>,
    color_hex: &'static str,
) {
    chart.set_draw_func(move |_, cr, width, height| {
        let history = history.borrow();
        let slice: Vec<f64> = history.iter().copied().collect();
        draw_metric_chart(cr, f64::from(width), f64::from(height), &slice, color_hex);
    });
}
