use super::control::control_center::{cancel_exiting_panels, close_all_panels};
use super::island::ui::popover::{cancel_exiting_island_popovers, dismiss_all_popovers};
use ui_kit::overlay::context_menu;

pub(crate) fn dismiss_all() {
    dismiss_panels_and_island_popovers();
    context_menu::dismiss_all();
}

pub(crate) fn dismiss_panels_and_island_popovers() {
    close_all_panels();
    dismiss_all_popovers();
}

pub(crate) fn cancel_exiting_overlays() {
    cancel_exiting_panels(None);
    cancel_exiting_island_popovers();
}
