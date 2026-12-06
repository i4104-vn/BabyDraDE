pub(crate) fn dismiss_all() {
    dismiss_panels_and_island_popovers();
    ui_kit::overlay::context_menu::dismiss_all();
}

pub(crate) fn dismiss_panels_and_island_popovers() {
    crate::control::control_center::close_all_panels();
    crate::island::ui::popover::dismiss_all_popovers();
}
