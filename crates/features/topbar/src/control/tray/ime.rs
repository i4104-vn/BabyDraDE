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

fn apply_local_state(
    state: &Rc<RefCell<ImeState>>,
    label: &gtk4::Label,
    language: &str,
    method: Option<&str>,
) {
    {
        let mut current = state.borrow_mut();
        current.language = language.to_string();
        if let Some(method) = method {
            current.method = method.to_string();
        }
    }
    label.set_text(label_text(&state.borrow()));
}

fn build_ime_menu(
    button: &gtk4::Button,
    state: &ImeState,
    local: &Rc<RefCell<ImeState>>,
    label: &gtk4::Label,
) -> ContextMenu {
    let vietnamese = state.language == "vi";
    let telex = state.method == "telex";
    let english = if vietnamese { "English" } else { "✓ English" };
    let vietnamese_item = if vietnamese {
        "✓ Tiếng Việt"
    } else {
        "Tiếng Việt"
    };
    let telex_item = if telex { "✓ Telex" } else { "Telex" };
    let vni_item = if telex { "VNI" } else { "✓ VNI" };

    let en_state = local.clone();
    let en_label = label.clone();
    let vi_state = local.clone();
    let vi_label = label.clone();
    let telex_state = local.clone();
    let telex_label = label.clone();
    let vni_state = local.clone();
    let vni_label = label.clone();

    ContextMenu::new(button)
        .with_position(PositionType::Bottom)
        .item(english, "", move || {
            crate::bridge::ime_set_language("en");
            apply_local_state(&en_state, &en_label, "en", None);
        })
        .item(vietnamese_item, "", move || {
            crate::bridge::ime_set_language("vi");
            apply_local_state(&vi_state, &vi_label, "vi", None);
        })
        .submenu("Kiểu gõ", None, move |menu| {
            menu.item(telex_item, "", move || {
                crate::bridge::ime_set_language("vi");
                crate::bridge::ime_set_method("telex");
                apply_local_state(&telex_state, &telex_label, "vi", Some("telex"));
            })
            .item(vni_item, "", move || {
                crate::bridge::ime_set_language("vi");
                crate::bridge::ime_set_method("vni");
                apply_local_state(&vni_state, &vni_label, "vi", Some("vni"));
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
    let press_label = label.clone();
    let press_menu = open_menu.clone();
    let gesture = gtk4::GestureClick::new();
    gesture.set_button(1);
    gesture.connect_pressed(move |_, _, _, _| {
        if let Some(previous) = press_menu.borrow_mut().take() {
            previous.popdown();
        }
        let menu = build_ime_menu(
            &press_button,
            &press_state.borrow(),
            &press_state,
            &press_label,
        );
        menu.widget().set_halign(gtk4::Align::End);
        menu.popup();
        menu.widget().set_halign(gtk4::Align::End);
        *press_menu.borrow_mut() = Some(menu);
    });
    button.add_controller(gesture);

    let poll_label = label.clone();
    let poll_state = state.clone();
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
        }
        glib::ControlFlow::Continue
    });

    button
}
