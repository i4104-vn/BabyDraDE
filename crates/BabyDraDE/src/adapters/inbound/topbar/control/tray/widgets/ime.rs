use crate::adapters::inbound::topbar::bridge;
use crate::application::ports::TopbarCommandPort;
use common::constants::island::{IME_CHARSETS, IME_METHODS};
use common::protocol::Event;
use gtk4::prelude::*;
use gtk4::PositionType;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::overlay::context_menu::ContextMenu;

struct ImeState {
    language: String,
    method: String,
    charset: String,
}

impl Default for ImeState {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            method: "telex".to_string(),
            charset: "unicode".to_string(),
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
    charset: Option<&str>,
) {
    {
        let mut current = state.borrow_mut();
        current.language = language.to_string();
        if let Some(method) = method {
            current.method = method.to_string();
        }
        if let Some(charset) = charset {
            current.charset = charset.to_string();
        }
    }
    label.set_text(label_text(&state.borrow()));
}

fn build_ime_menu(
    button: &gtk4::Button,
    state: &ImeState,
    local: &Rc<RefCell<ImeState>>,
    label: &gtk4::Label,
    commands: Arc<dyn TopbarCommandPort>,
) -> ContextMenu {
    let vietnamese = state.language == "vi";
    let english = if vietnamese { "English" } else { "✓ English" };
    let vietnamese_item = if vietnamese {
        "✓ Tiếng Việt"
    } else {
        "Tiếng Việt"
    };

    let en_state = local.clone();
    let en_label = label.clone();
    let vi_state = local.clone();
    let vi_label = label.clone();
    let en_commands = commands.clone();
    let vi_commands = commands.clone();
    let mut menu = ContextMenu::new(button)
        .with_position(PositionType::Bottom)
        .item(english, "", move || {
            en_commands.set_ime_language("en");
            apply_local_state(&en_state, &en_label, "en", None, None);
        })
        .item(vietnamese_item, "", move || {
            vi_commands.set_ime_language("vi");
            apply_local_state(&vi_state, &vi_label, "vi", None, None);
        });

    if vietnamese {
        let method_state = local.clone();
        let method_label = label.clone();
        let charset_state = local.clone();
        let charset_label = label.clone();
        let current_method = state.method.clone();
        let current_charset = state.charset.clone();
        let method_commands = commands.clone();
        let charset_commands = commands.clone();

        menu = menu
            .separator()
            .submenu("Kiểu gõ", None, move |menu| {
                let mut menu = menu;
                for (id, name) in IME_METHODS {
                    let item = if current_method == id {
                        format!("✓ {name}")
                    } else {
                        name.to_string()
                    };
                    let selected_state = method_state.clone();
                    let selected_label = method_label.clone();
                    let method_commands = method_commands.clone();
                    menu = menu.item(&item, "", move || {
                        method_commands.set_ime_language("vi");
                        method_commands.set_ime_method(id);
                        apply_local_state(&selected_state, &selected_label, "vi", Some(id), None);
                    });
                }
                menu
            })
            .submenu("Bảng mã", None, move |menu| {
                let mut menu = menu;
                for (id, name) in IME_CHARSETS {
                    let item = if current_charset == id {
                        format!("✓ {name}")
                    } else {
                        name.to_string()
                    };
                    let selected_state = charset_state.clone();
                    let selected_label = charset_label.clone();
                    let charset_commands = charset_commands.clone();
                    menu = menu.item(&item, "", move || {
                        charset_commands.set_ime_language("vi");
                        charset_commands.set_ime_charset(id);
                        apply_local_state(&selected_state, &selected_label, "vi", None, Some(id));
                    });
                }
                menu
            });
    }

    menu
}

pub(crate) fn create_ime_widget(commands: Arc<dyn TopbarCommandPort>) -> gtk4::Button {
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
    let press_commands = commands.clone();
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
            press_commands.clone(),
        );
        menu.widget().set_halign(gtk4::Align::End);
        menu.popup();
        menu.widget().set_halign(gtk4::Align::End);
        *press_menu.borrow_mut() = Some(menu);
    });
    button.add_controller(gesture);

    let event_label = label.clone();
    let event_state = state.clone();
    bridge::on_ime_event(move |event| {
        if let Event::ImeStateChanged {
            language,
            method,
            charset,
        } = event
        {
            let mut current = event_state.borrow_mut();
            if current.language != *language
                || current.method != *method
                || current.charset != *charset
            {
                current.language.clone_from(language);
                current.method.clone_from(method);
                current.charset.clone_from(charset);
                event_label.set_text(label_text(&current));
            }
        }
    });

    button
}
