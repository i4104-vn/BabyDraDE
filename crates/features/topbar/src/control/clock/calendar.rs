use chrono::Local;
use gtk4::prelude::*;

use crate::control::control_center::{
    register_panel, setup_click_outside_dismiss, unregister_panel, WindowSlot,
};
use services::i18n::trans;

pub mod render {
    use gtk4::prelude::*;
    use services::i18n::trans;

    use crate::control::{build_panel_window, PanelWindowContext};

    pub fn build_calendar(
        app: &gtk4::Application,
    ) -> (
        gtk4::ApplicationWindow,
        gtk4::Box,
        gtk4::Box,
        gtk4::Label,
        gtk4::Calendar,
        gtk4::Button,
        gtk4::Box,
    ) {
        let (c_win, blur_host, main_box) = build_panel_window(
            app,
            PanelWindowContext {
                title: "BabyDraDE Calendar",
                namespace: "babydra-calendar",
                window_css_class: "calendar-window",
                blur_css_class: "calendar-blur-host",
                box_css_class: "calendar-box",
                spacing: 12,
                width: 360,
                height: 520,
            },
        );

        let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        top_row.add_css_class("calendar-top-row");

        let date_label = gtk4::Label::new(None);
        date_label.add_css_class("calendar-top-date");
        date_label.set_halign(gtk4::Align::Start);
        date_label.set_hexpand(true);

        top_row.append(&date_label);
        main_box.append(&top_row);

        let calendar = gtk4::Calendar::new();
        calendar.add_css_class("calendar-widget");
        main_box.append(&calendar);

        let notif_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        notif_header.set_hexpand(true);

        let notif_title = gtk4::Label::new(Some(&trans("panel.notifications")));
        notif_title.add_css_class("notif-panel-title");
        notif_title.set_halign(gtk4::Align::Start);
        notif_title.set_hexpand(true);

        let clear_btn = gtk4::Button::with_label(&trans("panel.clear_all"));
        clear_btn.add_css_class("clear-all-btn");
        clear_btn.set_halign(gtk4::Align::End);

        notif_header.append(&notif_title);
        notif_header.append(&clear_btn);
        main_box.append(&notif_header);

        let scrolled_win = gtk4::ScrolledWindow::new();
        scrolled_win.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        scrolled_win.set_vexpand(true);
        scrolled_win.set_hexpand(true);
        scrolled_win.add_css_class("notif-scroll");

        let notif_stack = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        notif_stack.add_css_class("notif-stack-box");
        notif_stack.set_vexpand(true);
        notif_stack.set_valign(gtk4::Align::Start);

        scrolled_win.set_child(Some(&notif_stack));
        main_box.append(&scrolled_win);

        (
            c_win,
            blur_host,
            main_box,
            date_label,
            calendar,
            clear_btn,
            notif_stack,
        )
    }
}

fn format_current_date() -> String {
    let now = Local::now();
    let weekday_key = format!("weekday.{}", now.format("%a").to_string().to_lowercase());
    let weekday = trans(&weekday_key);
    let month_key = format!("month.{}", now.format("%m"));
    let month = trans(&month_key);

    let format_template = trans("panel.date_format");
    if format_template.contains("{weekday}") {
        format_template
            .replace("{weekday}", &weekday)
            .replace("{day}", &now.format("%d").to_string())
            .replace("{month}", &month)
    } else {
        now.format("%A, %d %B").to_string()
    }
}

fn setup_notifications_list(notif_stack: &gtk4::Box, clear_btn: &gtk4::Button) {
    let stack_c = notif_stack.clone();

    let render_empty = move || {
        while let Some(child) = stack_c.first_child() {
            stack_c.remove(&child);
        }

        let empty_label = gtk4::Label::new(Some(&trans("panel.no_notifications")));
        empty_label.add_css_class("notif-empty-label");
        empty_label.set_halign(gtk4::Align::Center);
        empty_label.set_valign(gtk4::Align::Center);
        empty_label.set_vexpand(true);
        stack_c.append(&empty_label);
    };

    render_empty();

    let render_empty_c = render_empty;
    clear_btn.connect_clicked(move |_| {
        render_empty_c();
    });
}

/// Opens the calendar panel, wiring dismissal, notifications and panel registration.
pub fn show_calendar_window(
    app: &gtk4::Application,
    cw_clone: WindowSlot,
) -> gtk4::ApplicationWindow {
    let (c_win, blur_host, _main_box, date_label, _calendar, clear_btn, notif_stack) =
        render::build_calendar(app);

    date_label.set_text(&format_current_date());

    setup_notifications_list(&notif_stack, &clear_btn);

    setup_click_outside_dismiss(&c_win, &blur_host);

    let cw_inner = cw_clone;
    let c_win_weak_close = c_win.downgrade();
    c_win.connect_close_request(move |_| {
        if let Some(win) = c_win_weak_close.upgrade() {
            unregister_panel(&win);
        }
        if let Ok(mut borrow) = cw_inner.try_borrow_mut() {
            *borrow = None;
        }
        glib::Propagation::Proceed
    });

    register_panel(&c_win);
    c_win.present();
    c_win
}
