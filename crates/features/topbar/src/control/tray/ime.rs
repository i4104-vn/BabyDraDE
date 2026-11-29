use gtk4::glib;
use gtk4::prelude::*;
use gtk4::PositionType;
use services::protocol::Event;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use ui_kit::overlay::context_menu::ContextMenu;

const POLL_INTERVAL_MS: u64 = 250;

struct ImeState {
    language: String,
    method: String,
}

impl Default for ImeState {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            method: "telex".to_string(),
        }
    }
}

fn label_text(state: &ImeState) -> &'static str {
    if state.language == "vi" {
        "VI"
    } else {
        "EN"
    }
}

fn build_ime_menu(button: &gtk4::Button, state: &ImeState) -> ContextMenu {
    let vietnamese = state.language == "vi";
    let telex = state.method == "telex";
    let english = if vietnamese { "✓ English" } else { "English" };
    let vietnamese_entry = if vietnamese {
        "✓ Tiếng Việt"
    } else {
        "Tiếng Việt"
    };
    let telex_entry = if telex { "✓ Telex" } else { "Telex" };
    let vni_entry = if telex { "VNI" } else { "✓ VNI" };

    ContextMenu::new(button)
        .with_position(PositionType::Bottom)
        .item(english, "", || crate::bridge::ime_set_language("en"))
        .item(vietnamese_entry, "", || {
            crate::bridge::ime_set_language("vi")
        })
        .submenu(vietnamese_entry, None, move |menu| {
            menu.item(telex_entry, "", || {
                crate::bridge::ime_set_language("vi");
                crate::bridge::ime_set_method("telex");
            })
            .item(vni_entry, "", || {
                crate::bridge::ime_set_language("vi");
                crate::bridge::ime_set_method("vni");
            })
        })
}

pub(crate) fn create_ime_widget() -> gtk4::Button {
    let _ = crate::bridge::subscribe_ime();

    let button = gtk4::Button::new();
    button.add_css_class("panel-tray-item-btn");
    button.set_cursor_from_name(Some("default"));

    let label = gtk4::Label::new(Some("EN"));
    label.add_css_class("status-text");
    button.set_child(Some(&label));

    let state = Rc::new(RefCell::new(ImeState::default()));
    let open_menu: Rc<RefCell<Option<ContextMenu>>> = Rc::new(RefCell::new(None));

    let press_button = button.clone();
    let press_state = state.clone();
    let press_menu = open_menu.clone();
    let gesture = gtk4::GestureClick::new();
    gesture.set_button(1);
    gesture.connect_pressed(move |_, _, _, _| {
        if let Some(previous) = press_menu.borrow_mut().take() {
            previous.popdown();
        }
        let menu = build_ime_menu(&press_button, &press_state.borrow());
        menu.widget().set_halign(gtk4::Align::End);
        menu.popup();
        menu.widget().set_halign(gtk4::Align::End);
        *press_menu.borrow_mut() = Some(menu);
    });
    button.add_controller(gesture);

    let poll_label = label.clone();
    let poll_state = state.clone();
    let poll_menu = open_menu.clone();
    let poll_button = button.clone();
    glib::timeout_add_local(Duration::from_millis(POLL_INTERVAL_MS), move || {
        let mut changed = false;
        for event in crate::bridge::poll_ime_events() {
            if let Event::ImeStateChanged { language, method } = event {
                let mut current = poll_state.borrow_mut();
                if current.language != language || current.method != method {
                    current.language = language;
                    current.method = method;
                    changed = true;
                }
            }
        }
        if changed {
            poll_label.set_text(label_text(&poll_state.borrow()));
            let mut slot = poll_menu.borrow_mut();
            if let Some(menu) = slot.take() {
                let was_open = menu.widget().is_visible();
                menu.popdown();
                if was_open {
                    let refreshed = build_ime_menu(&poll_button, &poll_state.borrow());
                    refreshed.widget().set_halign(gtk4::Align::End);
                    refreshed.popup();
                    refreshed.widget().set_halign(gtk4::Align::End);
                    *slot = Some(refreshed);
                }
            }
        }
        glib::ControlFlow::Continue
    });

    button
}
