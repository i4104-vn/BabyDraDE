use std::rc::Rc;

use gtk4::prelude::*;
use services::i18n::trans;

pub(super) struct PasswordDialog {
    pub(super) container: gtk4::Box,
    title: gtk4::Label,
    prompt: gtk4::Label,
    entry: gtk4::PasswordEntry,
    submit: gtk4::Button,
    cancel: gtk4::Button,
}

impl PasswordDialog {
    pub(super) fn new() -> Self {
        let container = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
        container.add_css_class("auth-dialog-card");
        container.set_halign(gtk4::Align::Center);
        container.set_valign(gtk4::Align::Center);
        container.set_width_request(420);
        container.set_visible(false);

        let title = gtk4::Label::new(Some(""));
        title.add_css_class("settings-row-title");
        title.set_halign(gtk4::Align::Start);

        let prompt = gtk4::Label::new(Some(""));
        prompt.add_css_class("settings-row-desc");
        prompt.set_halign(gtk4::Align::Start);
        prompt.set_wrap(true);

        let entry = gtk4::PasswordEntry::new();
        entry.set_show_peek_icon(true);
        entry.set_hexpand(true);

        let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        actions.set_halign(gtk4::Align::End);

        let submit = gtk4::Button::with_label(&trans("settings.save"));
        submit.add_css_class("suggested-action");
        submit.set_cursor_from_name(Some("pointer"));

        let cancel = gtk4::Button::with_label(&trans("explore.settings_close"));
        cancel.add_css_class("connect-pill-btn");
        cancel.set_cursor_from_name(Some("pointer"));

        actions.append(&submit);
        actions.append(&cancel);

        container.append(&title);
        container.append(&prompt);
        container.append(&entry);
        container.append(&actions);

        Self {
            container,
            title,
            prompt,
            entry,
            submit,
            cancel,
        }
    }

    pub(super) fn show_for(&self, title: &str, prompt: &str) {
        self.title.set_label(title);
        self.prompt.set_label(prompt);
        self.entry.set_text("");
        self.container.set_visible(true);
        self.entry.grab_focus();
    }

    pub(super) fn connect_submit(&self, callback: impl Fn(Option<String>) + 'static) {
        let callback = Rc::new(callback);

        let on_submit = Rc::clone(&callback);
        let entry = self.entry.clone();
        let container = self.container.clone();
        self.submit.connect_clicked(move |_| {
            let password = entry.text().to_string();
            container.set_visible(false);
            on_submit(Some(password));
        });

        let on_cancel = Rc::clone(&callback);
        let container = self.container.clone();
        self.cancel.connect_clicked(move |_| {
            container.set_visible(false);
            on_cancel(None);
        });
    }
}
