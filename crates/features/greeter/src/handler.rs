use common::PowerAction;
use gtk4::prelude::*;
use std::sync::mpsc;
use std::time::Duration;

use super::auth;
use super::render::GreeterWidgets;
use super::widgets::{save_last_user, top_bar::TopBarWidget};

/// Wires the clock, splash, power, and login callbacks into the greeter UI.
pub(crate) fn setup_handlers(greeter: &GreeterWidgets) {
    setup_clock(&greeter.top_bar);
    setup_splash_transition(greeter);
    setup_power_buttons(&greeter.top_bar);
    setup_login_flow(greeter);
}

fn format_date(fmt: &str, now: &chrono::DateTime<chrono::Local>) -> String {
    fmt.replace("{weekday}", &now.format("%A").to_string())
        .replace("{day}", &now.format("%d").to_string())
        .replace("{month}", &now.format("%B").to_string())
        .replace("{year}", &now.format("%Y").to_string())
}

fn update_clock_labels(clock: &gtk4::Label, date: &gtk4::Label, date_format: &str) {
    let now = chrono::Local::now();
    clock.set_text(&now.format("%H:%M").to_string());
    date.set_text(&format_date(date_format, &now));
}

/// Shows the current time and refreshes both labels once per second.
fn setup_clock(top_bar: &TopBarWidget) {
    let date_format = services::trans("greeter.date_format");
    update_clock_labels(&top_bar.clock_label, &top_bar.date_label, &date_format);

    let clock_label = top_bar.clock_label.clone();
    let date_label = top_bar.date_label.clone();
    glib::timeout_add_seconds_local(1, move || {
        update_clock_labels(&clock_label, &date_label, &date_format);
        glib::ControlFlow::Continue
    });
}

/// Hides the login form behind the splash for two seconds, then focuses the password field.
fn setup_splash_transition(greeter: &GreeterWidgets) {
    greeter.login.container.set_opacity(0.0);
    greeter.login.container.set_visible(false);
    greeter.splash.container.set_visible(true);
    greeter.splash.container.set_opacity(1.0);

    let splash = greeter.splash.container.clone();
    let login = greeter.login.container.clone();
    let pass_entry = greeter.login.pass_entry.clone();
    glib::timeout_add_seconds_local(2, move || {
        splash.set_opacity(0.0);
        splash.set_visible(false);
        login.set_visible(true);
        login.set_opacity(1.0);
        pass_entry.grab_focus();
        glib::ControlFlow::Break
    });
}

/// Spawns the `systemctl` command for a greeter power action.
///
/// Unsupported actions are ignored; spawn failures are logged.
fn power_action(action: PowerAction) {
    let Some(arg) = action.systemctl_arg() else {
        return;
    };
    if let Err(err) = std::process::Command::new("systemctl").arg(arg).spawn() {
        tracing::warn!("greeter power action '{arg}' failed: {err}");
    }
}

/// Connects the shutdown, reboot, and suspend buttons to their power actions.
fn setup_power_buttons(top_bar: &TopBarWidget) {
    top_bar
        .power_btn
        .connect_clicked(|_| power_action(PowerAction::Shutdown));
    top_bar
        .reboot_btn
        .connect_clicked(|_| power_action(PowerAction::Reboot));
    top_bar
        .suspend_btn
        .connect_clicked(|_| power_action(PowerAction::Sleep));
}

#[derive(Clone)]
struct LoginRefs {
    user_dropdown: gtk4::DropDown,
    users: Vec<String>,
    pass_entry: gtk4::PasswordEntry,
    login_btn: gtk4::Button,
    btn_spinner: gtk4::Spinner,
    power_btn: gtk4::Button,
    reboot_btn: gtk4::Button,
    suspend_btn: gtk4::Button,
    error_label: gtk4::Label,
    error_box: gtk4::Box,
    login_panel: gtk4::Box,
}

impl LoginRefs {
    fn from_greeter(greeter: &GreeterWidgets) -> Self {
        Self {
            user_dropdown: greeter.login.user_dropdown.clone(),
            users: greeter.login.users.clone(),
            pass_entry: greeter.login.pass_entry.clone(),
            login_btn: greeter.login.login_btn.clone(),
            btn_spinner: greeter.login.btn_spinner.clone(),
            power_btn: greeter.top_bar.power_btn.clone(),
            reboot_btn: greeter.top_bar.reboot_btn.clone(),
            suspend_btn: greeter.top_bar.suspend_btn.clone(),
            error_label: greeter.login.error_label.clone(),
            error_box: greeter.login.error_box.clone(),
            login_panel: greeter.login.login_panel.clone(),
        }
    }

    fn set_controls_sensitive(&self, sensitive: bool) {
        self.user_dropdown.set_sensitive(sensitive);
        self.pass_entry.set_sensitive(sensitive);
        self.login_btn.set_sensitive(sensitive);
        self.power_btn.set_sensitive(sensitive);
        self.reboot_btn.set_sensitive(sensitive);
        self.suspend_btn.set_sensitive(sensitive);
    }
}

/// Restores the login form and displays an authentication failure to the user.
fn show_login_error(refs: &LoginRefs, message: &str) {
    refs.btn_spinner.stop();
    refs.login_btn.set_child(Option::<&gtk4::Widget>::None);
    refs.login_btn.set_label("➔");
    refs.set_controls_sensitive(true);
    refs.error_label.set_text(message);
    refs.error_box.set_visible(true);
    refs.pass_entry.set_text("");
    refs.pass_entry.grab_focus();
    refs.login_panel.add_css_class("shake-error");
    let panel = refs.login_panel.clone();
    glib::timeout_add_local_once(Duration::from_millis(400), move || {
        panel.remove_css_class("shake-error");
    });
}

/// Wires button-click and Enter-key submission to a background authentication attempt.
fn setup_login_flow(greeter: &GreeterWidgets) {
    let refs = LoginRefs::from_greeter(greeter);

    let on_submit = {
        let refs = refs.clone();
        move || {
            if !refs.login_btn.is_sensitive() {
                return;
            }

            let user = refs
                .users
                .get(refs.user_dropdown.selected() as usize)
                .cloned()
                .unwrap_or_default();
            let password = refs.pass_entry.text().to_string();
            if user.is_empty() || password.is_empty() {
                return;
            }

            save_last_user(&user);
            refs.set_controls_sensitive(false);
            refs.btn_spinner.start();
            refs.login_btn.set_child(Some(&refs.btn_spinner));

            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(auth::do_login(user, password));
            });

            let completed = refs.clone();
            glib::timeout_add_local(Duration::from_millis(50), move || match rx.try_recv() {
                Ok(Ok(())) => {
                    completed.error_box.set_visible(false);
                    glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    show_login_error(&completed, &err);
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    show_login_error(&completed, "Authentication thread stopped unexpectedly");
                    glib::ControlFlow::Break
                }
            });
        }
    };

    let submit_button = on_submit.clone();
    greeter
        .login
        .login_btn
        .connect_clicked(move |_| submit_button());
    greeter
        .login
        .pass_entry
        .connect_activate(move |_| on_submit());
}
