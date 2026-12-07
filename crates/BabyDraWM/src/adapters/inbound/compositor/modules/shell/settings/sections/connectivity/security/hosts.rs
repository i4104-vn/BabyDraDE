use gtk4::prelude::*;
use services::i18n::trans;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

fn load_hosts_file(buffer: &gtk4::TextBuffer, status_badge: &gtk4::Label) {
    match fs::read_to_string("/etc/hosts") {
        Ok(content) => {
            buffer.set_text(&content);
            status_badge.set_text("/etc/hosts");
        }
        Err(err) => {
            status_badge.set_text(&format!("Error reading /etc/hosts: {err}"));
        }
    }
}

fn save_hosts_file(content: &str) -> Result<(), String> {
    let mut child = Command::new("pkexec")
        .arg("sh")
        .arg("-c")
        .arg("cat > /etc/hosts")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Failed to execute pkexec: {err}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        let _ = stdin.flush();
    }

    let output = child
        .wait_with_output()
        .map_err(|err| format!("Failed to wait for process: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err_msg = String::from_utf8_lossy(&output.stderr);
        Err(if err_msg.trim().is_empty() {
            "Authentication cancelled or permission denied".to_string()
        } else {
            err_msg.trim().to_string()
        })
    }
}

pub(crate) fn build_hosts() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);

    let header_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_box.set_margin_bottom(4);

    let title_label = gtk4::Label::new(Some(&trans("settings.hosts_title")));
    title_label.add_css_class("settings-page-title");
    title_label.set_halign(gtk4::Align::Start);

    let status_badge = gtk4::Label::new(Some("/etc/hosts"));
    status_badge.add_css_class("update-count-badge");
    status_badge.set_hexpand(true);
    status_badge.set_halign(gtk4::Align::Start);
    status_badge.set_valign(gtk4::Align::Center);

    let reload_btn = gtk4::Button::new();
    reload_btn.add_css_class("icon-btn");
    reload_btn.add_css_class("circular");
    reload_btn.set_cursor_from_name(Some("pointer"));
    reload_btn.set_valign(gtk4::Align::Center);
    reload_btn.set_size_request(34, 34);
    let reload_icon = ui_kit::get_icon("refresh", 16);
    reload_icon.set_pixel_size(16);
    reload_btn.set_child(Some(&reload_icon));
    reload_btn.set_tooltip_text(Some(&trans("settings.refresh")));

    let save_btn = gtk4::Button::with_label(&trans("settings.save_changes"));
    save_btn.add_css_class("suggested-action");
    save_btn.set_cursor_from_name(Some("pointer"));
    save_btn.set_valign(gtk4::Align::Center);

    header_box.append(&title_label);
    header_box.append(&status_badge);
    header_box.append(&reload_btn);
    header_box.append(&save_btn);
    container.append(&header_box);

    let glass_card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    glass_card.add_css_class("glass-panel");
    glass_card.set_vexpand(true);
    glass_card.set_valign(gtk4::Align::Fill);

    let text_view = gtk4::TextView::new();
    text_view.set_editable(true);
    text_view.set_cursor_visible(true);
    text_view.set_monospace(true);
    text_view.add_css_class("hosts-editor-text");

    let text_buffer = text_view.buffer();

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_valign(gtk4::Align::Fill);
    scroll.set_child(Some(&text_view));

    glass_card.append(&scroll);
    container.append(&glass_card);

    load_hosts_file(&text_buffer, &status_badge);

    let buffer_reload = text_buffer.clone();
    let badge_reload = status_badge.clone();
    reload_btn.connect_clicked(move |_| {
        load_hosts_file(&buffer_reload, &badge_reload);
    });

    let buffer_save = text_buffer;
    let badge_save = status_badge;
    save_btn.connect_clicked(move |btn| {
        let start_iter = buffer_save.start_iter();
        let end_iter = buffer_save.end_iter();
        let content = buffer_save.text(&start_iter, &end_iter, true).to_string();

        let badge = badge_save.clone();
        badge.set_text("Saving /etc/hosts...");
        btn.set_sensitive(false);

        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-hosts-save", move || {
            let _ = tx.send(save_hosts_file(&content));
        });

        let btn_c = btn.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            if let Ok(res) = rx.try_recv() {
                match res {
                    Ok(()) => badge.set_text("/etc/hosts saved successfully!"),
                    Err(err) => badge.set_text(&format!("Save failed: {err}")),
                }
                btn_c.set_sensitive(true);
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });

    container.upcast()
}
