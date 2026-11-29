use gtk4::prelude::*;

use super::popover::PowerPopover;
use crate::island::features::power::models::PowerAction;

/// Marks the selected power action and clears the highlight from the others.
pub fn highlight_selection(popover: &PowerPopover, selected_index: usize) {
    for (index, button) in popover.buttons.iter().enumerate() {
        if index == selected_index {
            button.container.add_css_class("selected");
        } else {
            button.container.remove_css_class("selected");
        }
    }
}

/// Closes the popover and executes the power action at the given index.
pub fn execute_power_action(index: usize, popover: &PowerPopover) {
    popover.popdown();
    if let Some(action) = PowerAction::from_index(index) {
        if let Err(error) = action.execute() {
            tracing::warn!("cannot execute power action {index}: {error}");
        }
    }
}
