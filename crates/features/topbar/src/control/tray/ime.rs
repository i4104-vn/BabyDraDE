<<<<<<< HEAD
use gtk4::glib;
=======
>>>>>>> refs/remotes/origin/main
use gtk4::prelude::*;
use gtk4::PositionType;
use services::protocol::Event;
use std::cell::RefCell;
use std::rc::Rc;
<<<<<<< HEAD
use std::time::Duration;
use ui_kit::overlay::context_menu::ContextMenu;

const POLL_INTERVAL_MS: u64 = 250;

=======
use ui_kit::overlay::context_menu::ContextMenu;

>>>>>>> refs/remotes/origin/main
const METHODS: [(&str, &str); 9] = [
    ("telex", "Telex"),
    ("vni", "VNI"),
    ("viqr", "VIQR"),
    ("microsoft", "Microsoft layout"),
    ("telex2", "Telex 2"),
    ("telex_w", "Telex W"),
    ("telex_vni", "Telex + VNI"),
    ("telex_vni_viqr", "Telex + VNI + VIQR"),
    ("vni_french", "VNI Bàn phím tiếng Pháp"),
];

const CHARSETS: [(&str, &str); 17] = [
    ("unicode", "Unicode"),
    ("tcvn3", "TCVN3 (ABC)"),
    ("vni_windows", "VNI Windows"),
    ("unicode_to_hop", "Unicode tổ hợp"),
    ("windows_1258", "Windows 1258 codepage"),
    ("viqr", "VIQR"),
    ("viscii", "VISCII"),
    ("vps", "VPS"),
    ("bkhcm1", "BKHCM 1"),
    ("bkhcm2", "BKHCM 2"),
    ("vietware_x", "Vietware X"),
    ("vietware_full", "Vietware Full"),
    ("utf8", "UTF-8"),
    ("ncr_decimal", "NCR Decimal"),
    ("ncr_hex", "NCR Hex"),
    ("unicode_c_string_hex", "Unicode C string Hex"),
    ("unicode_c_string_decimal", "Unicode C string Decimal"),
];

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
<<<<<<< HEAD
    let method_state = local.clone();
    let method_label = label.clone();
    let charset_state = local.clone();
    let charset_label = label.clone();
    let current_method = state.method.clone();
    let current_charset = state.charset.clone();

    ContextMenu::new(button)
=======
    let mut menu = ContextMenu::new(button)
>>>>>>> refs/remotes/origin/main
        .with_position(PositionType::Bottom)
        .item(english, "", move || {
            crate::bridge::ime_set_language("en");
            apply_local_state(&en_state, &en_label, "en", None, None);
        })
        .item(vietnamese_item, "", move || {
            crate::bridge::ime_set_language("vi");
            apply_local_state(&vi_state, &vi_label, "vi", None, None);
<<<<<<< HEAD
        })
        .submenu("Kiểu gõ", None, move |menu| {
            let mut menu = menu;
            for (id, name) in METHODS {
                let item = if current_method == id {
                    format!("✓ {name}")
                } else {
                    name.to_string()
                };
                let selected_state = method_state.clone();
                let selected_label = method_label.clone();
                menu = menu.item(&item, "", move || {
                    crate::bridge::ime_set_language("vi");
                    crate::bridge::ime_set_method(id);
                    apply_local_state(&selected_state, &selected_label, "vi", Some(id), None);
                });
            }
            menu
        })
        .submenu("Bảng mã", None, move |menu| {
            let mut menu = menu;
            for (id, name) in CHARSETS {
                let item = if current_charset == id {
                    format!("✓ {name}")
                } else {
                    name.to_string()
                };
                let selected_state = charset_state.clone();
                let selected_label = charset_label.clone();
                menu = menu.item(&item, "", move || {
                    crate::bridge::ime_set_language("vi");
                    crate::bridge::ime_set_charset(id);
                    apply_local_state(&selected_state, &selected_label, "vi", None, Some(id));
                });
            }
            menu
        })
=======
        });

    if vietnamese {
        let method_state = local.clone();
        let method_label = label.clone();
        let charset_state = local.clone();
        let charset_label = label.clone();
        let current_method = state.method.clone();
        let current_charset = state.charset.clone();

        menu = menu
            .separator()
            .submenu("Kiểu gõ", None, move |menu| {
                let mut menu = menu;
                for (id, name) in METHODS {
                    let item = if current_method == id {
                        format!("✓ {name}")
                    } else {
                        name.to_string()
                    };
                    let selected_state = method_state.clone();
                    let selected_label = method_label.clone();
                    menu = menu.item(&item, "", move || {
                        crate::bridge::ime_set_language("vi");
                        crate::bridge::ime_set_method(id);
                        apply_local_state(&selected_state, &selected_label, "vi", Some(id), None);
                    });
                }
                menu
            })
            .submenu("Bảng mã", None, move |menu| {
                let mut menu = menu;
                for (id, name) in CHARSETS {
                    let item = if current_charset == id {
                        format!("✓ {name}")
                    } else {
                        name.to_string()
                    };
                    let selected_state = charset_state.clone();
                    let selected_label = charset_label.clone();
                    menu = menu.item(&item, "", move || {
                        crate::bridge::ime_set_language("vi");
                        crate::bridge::ime_set_charset(id);
                        apply_local_state(&selected_state, &selected_label, "vi", None, Some(id));
                    });
                }
                menu
            });
    }

    menu
>>>>>>> refs/remotes/origin/main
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

<<<<<<< HEAD
    let poll_label = label.clone();
    let poll_state = state.clone();
    glib::timeout_add_local(Duration::from_millis(POLL_INTERVAL_MS), move || {
        let mut changed = false;
        for event in crate::bridge::poll_ime_events() {
            if let Event::ImeStateChanged {
                language,
                method,
                charset,
            } = event
            {
                let mut current = poll_state.borrow_mut();
                if current.language != language
                    || current.method != method
                    || current.charset != charset
                {
                    current.language = language;
                    current.method = method;
                    current.charset = charset;
                    changed = true;
                }
            }
        }
        if changed {
            poll_label.set_text(label_text(&poll_state.borrow()));
        }
        glib::ControlFlow::Continue
=======
    let event_label = label.clone();
    let event_state = state.clone();
    crate::bridge::on_ime_event(move |event| {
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
>>>>>>> refs/remotes/origin/main
    });

    button
}
