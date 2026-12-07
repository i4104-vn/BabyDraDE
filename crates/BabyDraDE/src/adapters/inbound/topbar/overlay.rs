use super::control::control_center::close_all_panels;
use super::island::ui::popover::dismiss_all_popovers;
use ui_kit::overlay::context_menu::dismiss_all as dismiss_context_menus;

pub(crate) fn dismiss_all() {
    dismiss_panels_and_island_popovers();
    dismiss_context_menus();
}

pub(crate) fn dismiss_panels_and_island_popovers() {
    close_all_panels();
    dismiss_all_popovers();
}
