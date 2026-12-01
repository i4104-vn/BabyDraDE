use gtk4::prelude::*;
use services::i18n::trans;

pub(crate) fn build_header(
    app: &gtk4::Application,
    window: &gtk4::ApplicationWindow,
) -> gtk4::Widget {
    let bar = gtk4::CenterBox::new();
    bar.add_css_class("settings-titlebar");
    bar.set_hexpand(true);

    let leading = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    leading.set_halign(gtk4::Align::Start);
    let collapse = gtk4::Button::new();
    collapse.set_child(Some(&ui_kit::get_icon("down", 16)));
    collapse.add_css_class("settings-titlebar-button");
    leading.append(&collapse);
    bar.set_start_widget(Some(&leading));

    let title = gtk4::Label::new(Some(&trans("settings.title")));
    title.add_css_class("settings-title");
    bar.set_center_widget(Some(&title));

    let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    controls.set_halign(gtk4::Align::End);

    let minimize = window_button("settings-window-minimize");
    let window_on_minimize = window.clone();
    minimize.connect_clicked(move |_| window_on_minimize.minimize());

    let maximize = window_button("settings-window-maximize");
    let window_on_maximize = window.clone();
    maximize.connect_clicked(move |_| {
        if window_on_maximize.is_maximized() {
            window_on_maximize.unmaximize();
        } else {
            window_on_maximize.maximize();
        }
    });

    let close = window_button("settings-window-close");
    let app_on_close = app.clone();
    close.connect_clicked(move |_| app_on_close.quit());

    controls.append(&minimize);
    controls.append(&maximize);
    controls.append(&close);
    bar.set_end_widget(Some(&controls));

    bar.upcast()
}

fn window_button(css_class: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("settings-window-button");
    button.add_css_class(css_class);
    button.set_valign(gtk4::Align::Center);
    button
}
