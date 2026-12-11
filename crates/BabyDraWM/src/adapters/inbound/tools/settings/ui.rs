use gtk4::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

pub(crate) fn page_title(text: &str) -> gtk4::Label {
    let label = gtk4::Label::new(Some(text));
    label.add_css_class("settings-page-title");
    label.set_halign(gtk4::Align::Start);
    label
}

pub(crate) fn page_header(title: &str) -> gtk4::Box {
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header.set_margin_bottom(4);
    let label = page_title(title);
    label.set_hexpand(true);
    header.append(&label);
    header
}

pub(crate) fn icon_button(
    icon: &str,
    tooltip: &str,
    size: i32,
    extra_class: Option<&str>,
) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("icon-btn");
    button.add_css_class("circular");
    if let Some(class) = extra_class {
        button.add_css_class(class);
    }
    button.set_cursor_from_name(Some("pointer"));
    button.set_valign(gtk4::Align::Center);
    button.set_child(Some(&ui_kit::get_icon(icon, size)));
    if !tooltip.is_empty() {
        button.set_tooltip_text(Some(tooltip));
    }
    button
}

pub(crate) fn card(extra_classes: &[&str]) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    for class in extra_classes {
        card.add_css_class(class);
    }
    card
}

pub(crate) fn card_grid(min_per_line: u32, max_per_line: u32) -> gtk4::FlowBox {
    let flow = gtk4::FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_min_children_per_line(min_per_line);
    flow.set_max_children_per_line(max_per_line);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);
    flow
}

pub(crate) fn scroll_view(child: &impl IsA<gtk4::Widget>) -> gtk4::ScrolledWindow {
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(child));
    scroll
}

pub(crate) fn poll_channel<T, F>(rx: Receiver<T>, interval: Duration, mut on_value: F)
where
    T: 'static,
    F: FnMut(T) + 'static,
{
    glib::timeout_add_local(interval, move || match rx.try_recv() {
        Ok(value) => {
            on_value(value);
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
    });
}

pub(crate) fn spawn_and_poll<T, W, F>(worker_name: &str, work: W, interval: Duration, on_value: F)
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    F: FnOnce(T) + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    if let Err(error) = common::threading::spawn_named(worker_name, move || {
        let _ = tx.send(work());
    }) {
        tracing::warn!("failed to start {worker_name}: {error}");
    }
    let mut on_value = Some(on_value);
    poll_channel(rx, interval, move |value| {
        if let Some(callback) = on_value.take() {
            callback(value);
        }
    });
}

#[allow(deprecated)]
pub(crate) fn pick_file<W, I, S, F>(
    anchor: &W,
    title: &str,
    filter_name: &str,
    patterns: I,
    accept_label: &str,
    on_accept: F,
) where
    W: IsA<gtk4::Widget>,
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    F: FnOnce(PathBuf) + 'static,
{
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some(filter_name));
    for pattern in patterns {
        filter.add_pattern(pattern.as_ref());
    }

    let parent = anchor
        .root()
        .and_then(|root| root.downcast::<gtk4::Window>().ok());
    let dialog = gtk4::FileChooserNative::new(
        Some(title),
        parent.as_ref(),
        gtk4::FileChooserAction::Open,
        Some(accept_label),
        Some("Cancel"),
    );
    dialog.add_filter(&filter);

    let on_accept = std::cell::RefCell::new(Some(on_accept));
    dialog.connect_response(move |dialog, response| {
        if response == gtk4::ResponseType::Accept {
            if let Some(path) = dialog.file().and_then(|file| file.path()) {
                if let Some(callback) = on_accept.take() {
                    callback(path);
                }
            }
        }
        dialog.destroy();
    });
    dialog.show();
}
