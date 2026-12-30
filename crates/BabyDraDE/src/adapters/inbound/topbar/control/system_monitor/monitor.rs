use super::render;
use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::overlay::dismiss_all;
use crate::application::ports::TopbarReadPort;
use crate::domain::topbar::SystemMetrics;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

struct MonitorTargets {
    icon: gtk4::DrawingArea,
    popover: gtk4::Popover,
    values: Rc<RefCell<(f64, f64)>>,
    cpu_chart: gtk4::DrawingArea,
    ram_chart: gtk4::DrawingArea,
    gpu_chart: gtk4::DrawingArea,
    cpu_history: Rc<RefCell<VecDeque<f64>>>,
    ram_history: Rc<RefCell<VecDeque<f64>>>,
    gpu_history: Rc<RefCell<VecDeque<f64>>>,
    cpu_label: gtk4::Label,
    ram_label: gtk4::Label,
    ram_detail: gtk4::Label,
    gpu_label: gtk4::Label,
}

fn start_metrics_poller(reader: Arc<dyn TopbarReadPort>, targets: MonitorTargets) {
    spawn_poller(
        "status-system-monitor",
        Duration::from_secs(1),
        move || reader.system_metrics(),
        move |snapshot: SystemMetrics| {
            let prev = *targets.values.borrow();
            let icon_changed = (prev.0 - snapshot.cpu_percent).abs() >= 0.5
                || (prev.1 - snapshot.ram_percent).abs() >= 0.5;
            *targets.values.borrow_mut() = (snapshot.cpu_percent, snapshot.ram_percent);
            if icon_changed {
                targets.icon.queue_draw();
            }

            let visible = targets.popover.is_visible();
            if visible {
                targets
                    .cpu_label
                    .set_text(&format!("CPU Usage: {:.1}%", snapshot.cpu_percent));
                targets
                    .ram_label
                    .set_text(&format!("RAM Usage: {:.1}%", snapshot.ram_percent));
                targets.ram_detail.set_text(&format!(
                    "{:.2} GB / {:.2} GB",
                    snapshot.ram_used_gb, snapshot.ram_total_gb
                ));
                targets
                    .gpu_label
                    .set_text(&format!("GPU Usage: {:.1}%", snapshot.gpu_percent));
            }

            for (hist, chart, value) in [
                (
                    &targets.cpu_history,
                    &targets.cpu_chart,
                    snapshot.cpu_percent,
                ),
                (
                    &targets.ram_history,
                    &targets.ram_chart,
                    snapshot.ram_percent,
                ),
                (
                    &targets.gpu_history,
                    &targets.gpu_chart,
                    snapshot.gpu_percent,
                ),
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
}

pub fn create_monitor_icon(
    initial: SystemMetrics,
    reader: Arc<dyn TopbarReadPort>,
) -> gtk4::DrawingArea {
    let icon = gtk4::DrawingArea::new();
    icon.add_css_class("status-icon");
    icon.set_content_width(20);
    icon.set_content_height(16);
    icon.set_size_request(20, 16);

    let (tooltip, cpu_chart, ram_chart, gpu_chart, cpu_label, ram_label, ram_detail, gpu_label) =
        render::build_sys_monitor(icon.upcast_ref::<gtk4::Widget>());

    let cpu_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.cpu_percent; 30])));
    let ram_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.ram_percent; 30])));
    let gpu_history = Rc::new(RefCell::new(VecDeque::from(vec![initial.gpu_percent; 30])));

    render::setup_chart_draw(&cpu_chart, cpu_history.clone(), "#3b82f6");
    render::setup_chart_draw(&ram_chart, ram_history.clone(), "#a855f7");
    render::setup_chart_draw(&gpu_chart, gpu_history.clone(), "#10b981");

    let values = Rc::new(RefCell::new((initial.cpu_percent, initial.ram_percent)));
    render::attach_icon_draw(&icon, &values);

    let cpu_hover = cpu_chart.clone();
    let ram_hover = ram_chart.clone();
    let gpu_hover = gpu_chart.clone();
    tooltip.attach_hover(
        &icon,
        Some(Rc::new(move || {
            cpu_hover.queue_draw();
            ram_hover.queue_draw();
            gpu_hover.queue_draw();
            dismiss_all();
        })),
    );

    start_metrics_poller(
        reader,
        MonitorTargets {
            icon: icon.clone(),
            popover: tooltip.popover.clone(),
            values,
            cpu_chart,
            ram_chart,
            gpu_chart,
            cpu_history,
            ram_history,
            gpu_history,
            cpu_label,
            ram_label,
            ram_detail,
            gpu_label,
        },
    );

    icon
}
