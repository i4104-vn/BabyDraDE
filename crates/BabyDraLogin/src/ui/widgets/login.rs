use super::avatar::{create_avatar_img, set_avatar_for_user};
use crate::config::get_last_user;
use common::constants::greeter::{
    GREETER_AVATAR_SIZE, GREETER_FOCUS_DELAY_MS, GREETER_LOGIN_FIELD_SPACING,
    GREETER_LOGIN_INDICATOR_SIZE, GREETER_LOGIN_PANEL_SPACING, GREETER_NOBODY_UID,
    GREETER_REGULAR_UID_MIN, GREETER_SCROLL_ANIMATION_MS, GREETER_SCROLL_SNAP_DELAY_MS,
    GREETER_STEP_TRANSITION_MS, GREETER_USER_TILES_VISIBLE, GREETER_USER_TILE_AVATAR_SIZE,
    GREETER_USER_TILE_HEIGHT, GREETER_USER_TILE_SPACING, GREETER_USER_TILE_WIDTH,
};
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use gtk4::{
    Align, Box, Button, Label, Orientation, PasswordEntry, PolicyType, ScrolledWindow, Spinner,
    Stack, StackTransitionType,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(crate) struct LoginWidget {
    pub(crate) container: Box,
    pub(crate) login_panel: Box,
    pub(crate) user_buttons: Vec<Button>,
    pub(crate) scroll_prev_btn: Button,
    pub(crate) scroll_next_btn: Button,
    pub(crate) back_btn: Button,
    pub(crate) users: Vec<String>,
    pub(crate) selected_index: Rc<Cell<usize>>,
    pub(crate) pass_entry: PasswordEntry,
    pub(crate) btn_spinner: Spinner,
    pub(crate) error_box: Box,
    pub(crate) error_label: Label,
}

pub(crate) fn get_system_users() -> Vec<String> {
    let mut normal_users = Vec::new();
    let mut fallback_users = Vec::new();

    if let Ok(content) = std::fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let Some((username, uid, shell)) = parse_passwd_entry(line) else {
                continue;
            };
            if username == "root" || username == "greeter" {
                continue;
            }
            let is_nologin = shell.ends_with("nologin")
                || shell.ends_with("false")
                || shell.ends_with("git-shell");
            if uid >= GREETER_REGULAR_UID_MIN && uid != GREETER_NOBODY_UID && !is_nologin {
                normal_users.push(username.to_string());
            } else if !is_nologin {
                fallback_users.push(username.to_string());
            }
        }
    }

    let mut users = if !normal_users.is_empty() {
        normal_users
    } else if !fallback_users.is_empty() {
        fallback_users
    } else {
        vec![std::env::var("USER").unwrap_or_else(|_| "user".to_string())]
    };
    users.sort();
    users.dedup();
    users
}

fn parse_passwd_entry(line: &str) -> Option<(&str, u32, &str)> {
    let mut fields = line.trim().split(':');
    let username = fields.next()?;
    fields.next()?;
    let uid = fields.next()?.parse().unwrap_or(0);
    fields.next()?;
    fields.next()?;
    fields.next()?;
    let shell = fields.next()?;
    Some((username, uid, shell))
}

fn tiles_viewport_width(user_count: usize) -> i32 {
    let visible = user_count.min(GREETER_USER_TILES_VISIBLE);
    if visible == 0 {
        return 0;
    }
    visible as i32 * GREETER_USER_TILE_WIDTH + (visible as i32 - 1) * GREETER_USER_TILE_SPACING
}

fn adjacent_index(current: usize, user_count: usize, delta: i32) -> Option<usize> {
    if user_count == 0 {
        return None;
    }
    let next = (current as i32 + delta).rem_euclid(user_count as i32);
    Some(next as usize)
}

fn scroll_step() -> f64 {
    (GREETER_USER_TILE_WIDTH + GREETER_USER_TILE_SPACING) as f64
}

fn clamped_offset(adjustment: &gtk4::Adjustment, value: f64) -> f64 {
    let max = (adjustment.upper() - adjustment.page_size()).max(adjustment.lower());
    value.clamp(adjustment.lower(), max)
}

fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn nearest_tile_offset(value: f64) -> f64 {
    (value / scroll_step()).round() * scroll_step()
}

/// Animates the slider adjustment with an ease-out curve and snaps it back
/// to the nearest tile boundary once free scrolling (drag or wheel) settles.
#[derive(Clone)]
struct SliderAnimator {
    generation: Rc<Cell<u64>>,
    snap_generation: Rc<Cell<u64>>,
}

impl SliderAnimator {
    fn new() -> Self {
        Self {
            generation: Rc::new(Cell::new(0)),
            snap_generation: Rc::new(Cell::new(0)),
        }
    }

    fn animate_to(&self, adjustment: &gtk4::Adjustment, target: f64) {
        let target = clamped_offset(adjustment, target);
        let start = adjustment.value();
        self.generation.set(self.generation.get().wrapping_add(1));
        if (target - start).abs() < 0.5 {
            adjustment.set_value(target);
            return;
        }

        let generation = self.generation.clone();
        let current = generation.get();
        let adjustment = adjustment.clone();
        let started = Instant::now();
        glib::timeout_add_local(Duration::from_millis(16), move || {
            if generation.get() != current {
                return glib::ControlFlow::Break;
            }
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;
            let progress = elapsed / GREETER_SCROLL_ANIMATION_MS as f64;
            if progress >= 1.0 {
                adjustment.set_value(target);
                return glib::ControlFlow::Break;
            }
            adjustment.set_value(start + (target - start) * ease_out_cubic(progress));
            glib::ControlFlow::Continue
        });
    }

    fn scroll_to_index(&self, adjustment: &gtk4::Adjustment, index: usize) {
        self.animate_to(adjustment, index as f64 * scroll_step());
    }

    fn schedule_snap(&self, adjustment: &gtk4::Adjustment) {
        self.snap_generation
            .set(self.snap_generation.get().wrapping_add(1));
        let snap_generation = self.snap_generation.clone();
        let current = snap_generation.get();
        let animator = self.clone();
        let adjustment = adjustment.clone();
        glib::timeout_add_local_once(
            Duration::from_millis(GREETER_SCROLL_SNAP_DELAY_MS),
            move || {
                if snap_generation.get() == current {
                    animator.animate_to(&adjustment, nearest_tile_offset(adjustment.value()));
                }
            },
        );
    }
}

fn update_slider_buttons(adjustment: &gtk4::Adjustment, prev: &Button, next: &Button) {
    let max = (adjustment.upper() - adjustment.page_size()).max(adjustment.lower());
    prev.set_sensitive(adjustment.value() > adjustment.lower() + 0.5);
    next.set_sensitive(adjustment.value() < max - 0.5);
}

fn apply_selection(
    buttons: &[Button],
    selected: &Cell<usize>,
    username_label: &Label,
    avatar_holder: &Box,
    users: &[String],
    index: usize,
) -> bool {
    let Some(user) = users.get(index) else {
        return false;
    };
    selected.set(index);
    for (i, button) in buttons.iter().enumerate() {
        if i == index {
            button.add_css_class("user-tile-selected");
        } else {
            button.remove_css_class("user-tile-selected");
        }
    }
    username_label.set_text(user);
    set_avatar_for_user(avatar_holder, user);
    true
}

fn grab_focus_delayed<W: glib::object::IsA<gtk4::Widget> + Clone>(widget: &W) {
    widget.grab_focus();
    let widget = widget.clone();
    glib::timeout_add_local_once(Duration::from_millis(GREETER_FOCUS_DELAY_MS), move || {
        widget.grab_focus();
    });
}

fn enter_password_step(steps: &Stack, pass_entry: &PasswordEntry, error_box: &Box) {
    steps.set_visible_child_full("password", StackTransitionType::SlideLeft);
    error_box.set_visible(false);
    pass_entry.set_text("");
    grab_focus_delayed(pass_entry);
}

fn enter_user_step(
    buttons: &[Button],
    selected: &Cell<usize>,
    steps: &Stack,
    pass_entry: &PasswordEntry,
    error_box: &Box,
    animator: &SliderAnimator,
    adjustment: &gtk4::Adjustment,
) {
    steps.set_visible_child_full("user", StackTransitionType::SlideRight);
    pass_entry.set_text("");
    error_box.set_visible(false);
    animator.scroll_to_index(adjustment, selected.get());
    if let Some(button) = buttons.get(selected.get()) {
        grab_focus_delayed(button);
    }
}

/// Widget clones shared by the user-selection callbacks (tiles, arrow keys,
/// back button), so every entry point drives the same two steps.
#[derive(Clone)]
struct SelectionRefs {
    buttons: Vec<Button>,
    selected: Rc<Cell<usize>>,
    users: Vec<String>,
    username_label: Label,
    avatar_holder: Box,
    adjustment: gtk4::Adjustment,
    on_user_selected: Rc<dyn Fn(&str)>,
    steps: Stack,
    animator: SliderAnimator,
    pass_entry: PasswordEntry,
    error_box: Box,
}

impl SelectionRefs {
    fn preview(&self, index: usize) -> bool {
        let applied = apply_selection(
            &self.buttons,
            &self.selected,
            &self.username_label,
            &self.avatar_holder,
            &self.users,
            index,
        );
        if applied {
            if let Some(user) = self.users.get(index) {
                (self.on_user_selected)(user);
            }
            self.animator.scroll_to_index(&self.adjustment, index);
        }
        applied
    }

    fn choose(&self, index: usize) {
        if self.preview(index) {
            enter_password_step(&self.steps, &self.pass_entry, &self.error_box);
        }
    }

    fn back(&self) {
        if !self.pass_entry.is_sensitive() {
            return;
        }
        enter_user_step(
            &self.buttons,
            &self.selected,
            &self.steps,
            &self.pass_entry,
            &self.error_box,
            &self.animator,
            &self.adjustment,
        );
    }
}

pub(crate) fn build(on_user_selected: Rc<dyn Fn(&str)>) -> LoginWidget {
    let container = Box::new(Orientation::Vertical, 0);
    container.set_valign(Align::Center);
    container.set_halign(Align::Center);
    container.add_css_class("login-box");

    let login_panel = Box::new(Orientation::Vertical, GREETER_LOGIN_PANEL_SPACING);
    login_panel.add_css_class("login-panel");
    login_panel.set_halign(Align::Center);
    login_panel.set_valign(Align::Center);

    let users = get_system_users();

    let default_user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let target_user = match get_last_user() {
        Some(last) if users.contains(&last) => last,
        _ if users.contains(&default_user) => default_user,
        _ => users.first().cloned().unwrap_or(default_user),
    };
    let initial_index = users
        .iter()
        .position(|user| user == &target_user)
        .unwrap_or(0);
    let selected_index = Rc::new(Cell::new(initial_index));

    // Step 1: pick a user from the horizontal tile slider.
    let user_step = Box::new(Orientation::Vertical, GREETER_LOGIN_PANEL_SPACING);
    user_step.set_halign(Align::Center);
    user_step.set_valign(Align::Center);

    let select_title = Label::new(Some(&services::trans("greeter.select_user")));
    select_title.add_css_class("login-select-title");
    select_title.set_halign(Align::Center);
    user_step.append(&select_title);

    let tiles_box = Box::new(Orientation::Horizontal, GREETER_USER_TILE_SPACING);
    tiles_box.set_margin_top(8);
    tiles_box.set_margin_bottom(8);
    let mut user_buttons = Vec::with_capacity(users.len());
    for (index, user) in users.iter().enumerate() {
        let tile = Button::new();
        tile.add_css_class("user-tile");
        if index == initial_index {
            tile.add_css_class("user-tile-selected");
        }
        tile.set_cursor_from_name(Some("pointer"));
        tile.set_size_request(GREETER_USER_TILE_WIDTH, GREETER_USER_TILE_HEIGHT);
        tile.set_tooltip_text(Some(user));

        let tile_box = Box::new(Orientation::Vertical, 12);
        tile_box.set_halign(Align::Center);
        tile_box.set_valign(Align::Center);

        let tile_avatar = Box::new(Orientation::Vertical, 0);
        tile_avatar.add_css_class("avatar-inner");
        tile_avatar.set_halign(Align::Center);
        tile_avatar.set_valign(Align::Center);
        tile_avatar.append(&create_avatar_img(
            GREETER_USER_TILE_AVATAR_SIZE,
            Some(user),
        ));
        tile_box.append(&tile_avatar);

        let name_label = Label::new(Some(user));
        name_label.add_css_class("user-tile-name");
        name_label.set_halign(Align::Center);
        name_label.set_max_width_chars(16);
        name_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        tile_box.append(&name_label);

        tile.set_child(Some(&tile_box));
        tiles_box.append(&tile);
        user_buttons.push(tile);
    }

    let user_scroller = ScrolledWindow::new();
    user_scroller.add_css_class("user-scroller");
    user_scroller.set_policy(PolicyType::External, PolicyType::Never);
    user_scroller.set_hexpand(false);
    user_scroller.set_vexpand(false);
    user_scroller.set_size_request(tiles_viewport_width(users.len()), -1);
    user_scroller.set_child(Some(&tiles_box));
    let user_adjustment = user_scroller.hadjustment();

    let many_users = users.len() > GREETER_USER_TILES_VISIBLE;
    let slider_row = Box::new(Orientation::Horizontal, 12);
    slider_row.set_halign(Align::Center);
    slider_row.set_valign(Align::Center);

    let scroll_prev_btn = Button::from_icon_name("go-previous-symbolic");
    scroll_prev_btn.add_css_class("user-slider-btn");
    scroll_prev_btn.set_cursor_from_name(Some("pointer"));
    scroll_prev_btn.set_valign(Align::Center);
    scroll_prev_btn.set_visible(many_users);

    let scroll_next_btn = Button::from_icon_name("go-next-symbolic");
    scroll_next_btn.add_css_class("user-slider-btn");
    scroll_next_btn.set_cursor_from_name(Some("pointer"));
    scroll_next_btn.set_valign(Align::Center);
    scroll_next_btn.set_visible(many_users);

    slider_row.append(&scroll_prev_btn);
    slider_row.append(&user_scroller);
    slider_row.append(&scroll_next_btn);
    user_step.append(&slider_row);

    // Step 2: password for the picked user, mirroring the lock screen card
    // (avatar, username, centered pill entry).
    let password_step = Box::new(Orientation::Vertical, GREETER_LOGIN_PANEL_SPACING);
    password_step.set_halign(Align::Center);
    password_step.set_valign(Align::Center);

    let back_btn = Button::from_icon_name("go-previous-symbolic");
    back_btn.add_css_class("back-btn");
    back_btn.set_cursor_from_name(Some("pointer"));
    back_btn.set_halign(Align::Start);
    back_btn.set_valign(Align::Center);
    back_btn.set_tooltip_text(Some(&services::trans("greeter.other_user")));
    password_step.append(&back_btn);

    let avatar_ring = Box::new(Orientation::Vertical, 0);
    avatar_ring.add_css_class("avatar-ring");
    avatar_ring.set_halign(Align::Center);
    avatar_ring.set_valign(Align::Center);
    let avatar_inner = Box::new(Orientation::Vertical, 0);
    avatar_inner.add_css_class("avatar-inner");
    avatar_inner.set_halign(Align::Center);
    avatar_inner.set_valign(Align::Center);
    avatar_inner.append(&create_avatar_img(GREETER_AVATAR_SIZE, Some(&target_user)));
    avatar_ring.append(&avatar_inner);
    password_step.append(&avatar_ring);

    let username_label = Label::new(Some(&target_user));
    username_label.add_css_class("login-username-label");
    username_label.set_halign(Align::Center);
    password_step.append(&username_label);

    let pass_entry = PasswordEntry::new();
    pass_entry.set_placeholder_text(Some(&services::trans("greeter.password")));
    pass_entry.set_alignment(0.5);
    pass_entry.add_css_class("login-input");
    pass_entry.set_halign(Align::Center);
    password_step.append(&pass_entry);

    // Fixed-height slot for the spinner/error so the password step does not
    // change height (and shift the card) when either appears.
    let status_slot = Box::new(Orientation::Vertical, 0);
    status_slot.add_css_class("login-status-slot");
    status_slot.set_halign(Align::Center);
    status_slot.set_valign(Align::Center);

    let btn_spinner = Spinner::new();
    btn_spinner.set_size_request(GREETER_LOGIN_INDICATOR_SIZE, GREETER_LOGIN_INDICATOR_SIZE);
    btn_spinner.set_halign(Align::Center);
    btn_spinner.set_valign(Align::Center);
    btn_spinner.set_visible(false);
    status_slot.append(&btn_spinner);

    let error_box = Box::new(Orientation::Horizontal, GREETER_LOGIN_FIELD_SPACING);
    error_box.add_css_class("error-badge");
    error_box.set_halign(Align::Center);
    error_box.set_visible(false);
    let error_icon = gtk4::Image::from_icon_name("dialog-error-symbolic");
    error_icon.set_pixel_size(GREETER_LOGIN_INDICATOR_SIZE);
    let error_label = Label::new(None);
    error_label.add_css_class("error-msg");
    error_box.append(&error_icon);
    error_box.append(&error_label);
    status_slot.append(&error_box);

    password_step.append(&status_slot);

    let steps = Stack::new();
    steps.set_transition_duration(GREETER_STEP_TRANSITION_MS);
    steps.add_named(&user_step, Some("user"));
    steps.add_named(&password_step, Some("password"));
    steps.set_visible_child_name("user");
    login_panel.append(&steps);
    container.append(&login_panel);

    let selection = SelectionRefs {
        buttons: user_buttons.clone(),
        selected: selected_index.clone(),
        users: users.clone(),
        username_label: username_label.clone(),
        avatar_holder: avatar_inner.clone(),
        adjustment: user_adjustment.clone(),
        on_user_selected,
        steps: steps.clone(),
        animator: SliderAnimator::new(),
        pass_entry: pass_entry.clone(),
        error_box: error_box.clone(),
    };

    for (index, button) in user_buttons.iter().enumerate() {
        let refs = selection.clone();
        button.connect_has_focus_notify(move |button| {
            if button.has_focus() {
                refs.preview(index);
            }
        });

        let refs = selection.clone();
        button.connect_clicked(move |_| refs.choose(index));
    }

    let arrow_keys = gtk4::EventControllerKey::new();
    {
        let refs = selection.clone();
        arrow_keys.connect_key_pressed(move |_, keyval, _, _| {
            let target = match keyval {
                gtk4::gdk::Key::Left => adjacent_index(refs.selected.get(), refs.users.len(), -1),
                gtk4::gdk::Key::Right => adjacent_index(refs.selected.get(), refs.users.len(), 1),
                gtk4::gdk::Key::Home => Some(0),
                gtk4::gdk::Key::End => refs.users.len().checked_sub(1),
                _ => None,
            };
            let Some(target) = target else {
                return Propagation::Proceed;
            };
            if refs.preview(target) {
                if let Some(button) = refs.buttons.get(target) {
                    button.grab_focus();
                }
                Propagation::Stop
            } else {
                Propagation::Proceed
            }
        });
    }
    user_step.add_controller(arrow_keys);

    {
        let refs = selection.clone();
        back_btn.connect_clicked(move |_| refs.back());
    }

    let escape_key = gtk4::EventControllerKey::new();
    {
        let refs = selection.clone();
        escape_key.connect_key_pressed(move |_, keyval, _, _| {
            if keyval == gtk4::gdk::Key::Escape {
                refs.back();
                Propagation::Stop
            } else {
                Propagation::Proceed
            }
        });
    }
    password_step.add_controller(escape_key);

    {
        let animator = selection.animator.clone();
        let adjustment = user_adjustment.clone();
        scroll_prev_btn.connect_clicked(move |_| {
            animator.animate_to(&adjustment, adjustment.value() - scroll_step());
        });
    }
    {
        let animator = selection.animator.clone();
        let adjustment = user_adjustment.clone();
        scroll_next_btn.connect_clicked(move |_| {
            animator.animate_to(&adjustment, adjustment.value() + scroll_step());
        });
    }
    {
        let animator = selection.animator.clone();
        user_adjustment.connect_value_changed(move |adjustment| animator.schedule_snap(adjustment));
    }
    {
        let prev = scroll_prev_btn.clone();
        let next = scroll_next_btn.clone();
        user_adjustment.connect_value_changed(move |adjustment| {
            update_slider_buttons(adjustment, &prev, &next)
        });
    }
    {
        let prev = scroll_prev_btn.clone();
        let next = scroll_next_btn.clone();
        user_adjustment
            .connect_changed(move |adjustment| update_slider_buttons(adjustment, &prev, &next));
    }
    update_slider_buttons(&user_adjustment, &scroll_prev_btn, &scroll_next_btn);

    LoginWidget {
        container,
        login_panel,
        user_buttons,
        scroll_prev_btn,
        scroll_next_btn,
        back_btn,
        users,
        selected_index,
        pass_entry,
        btn_spinner,
        error_box,
        error_label,
    }
}

impl LoginWidget {
    pub(crate) fn selected_user(&self) -> Option<String> {
        self.users.get(self.selected_index.get()).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_width_shows_at_most_three_tiles() {
        assert_eq!(tiles_viewport_width(0), 0);
        assert_eq!(tiles_viewport_width(1), GREETER_USER_TILE_WIDTH);
        assert_eq!(
            tiles_viewport_width(2),
            2 * GREETER_USER_TILE_WIDTH + GREETER_USER_TILE_SPACING
        );
        assert_eq!(
            tiles_viewport_width(3),
            3 * GREETER_USER_TILE_WIDTH + 2 * GREETER_USER_TILE_SPACING
        );
        assert_eq!(tiles_viewport_width(9), tiles_viewport_width(3));
    }

    #[test]
    fn adjacent_index_wraps_around_both_ends() {
        assert_eq!(adjacent_index(0, 3, -1), Some(2));
        assert_eq!(adjacent_index(2, 3, 1), Some(0));
        assert_eq!(adjacent_index(1, 3, 1), Some(2));
        assert_eq!(adjacent_index(1, 3, -1), Some(0));
        assert_eq!(adjacent_index(0, 0, 1), None);
    }

    #[test]
    fn ease_out_cubic_starts_slow_and_settles() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!((ease_out_cubic(0.5) - 0.875).abs() < f64::EPSILON);
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
    }

    #[test]
    fn nearest_tile_offset_snaps_to_tile_boundaries() {
        let step = scroll_step();
        assert_eq!(nearest_tile_offset(0.0), 0.0);
        assert_eq!(nearest_tile_offset(step * 0.4), 0.0);
        assert_eq!(nearest_tile_offset(step * 0.6), step);
        assert_eq!(nearest_tile_offset(step * 2.49), step * 2.0);
        assert_eq!(nearest_tile_offset(step * 3.0), step * 3.0);
    }
}
