pub(crate) fn dismiss_all() {
    dismiss_panels_and_island_popovers();
    ui_kit::overlay::context_menu::dismiss_all();
}

pub(crate) fn dismiss_panels_and_island_popovers() {
    crate::modules::shell::topbar::control::control_center::close_all_panels();
    crate::modules::shell::topbar::island::ui::popover::dismiss_all_popovers();
}
