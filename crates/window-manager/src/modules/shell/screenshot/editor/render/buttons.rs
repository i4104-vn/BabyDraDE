//! Reusable toolbar button and separator constructors.

use gtk4::prelude::*;

/// Creates a flat, circular toolbar button with the given icon.
pub(super) fn toolbar_button(icon: &str, tooltip: &str) -> gtk4::Button {
    let btn = gtk4::Button::builder()
        .child(&ui_kit::icons::get_icon(icon, 16))
        .build();
    btn.set_tooltip_text(Some(tooltip));
    btn.add_css_class("flat");
    btn.add_css_class("screenshot-toolbar-btn");
    btn
}

/// Appends a styled capsule separator to a toolbar.
///
/// # Arguments
///
/// * `toolbar` - Toolbar box receiving the separator.
pub(super) fn append_separator(toolbar: &gtk4::Box) {
    let separator = gtk4::Label::new(Some("│"));
    separator.add_css_class("capsule-separator");
    toolbar.append(&separator);
}
