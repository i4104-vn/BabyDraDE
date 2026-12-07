use super::popover::PowerPopover;
use crate::adapters::inbound::topbar::island::features::power::models::PowerAction;
use crate::application::commands::power::{ExecutePowerActionCommand, ExecutePowerActionHandler};
use gtk4::prelude::*;
use std::sync::Arc;

pub fn highlight_selection(popover: &PowerPopover, selected_index: usize) {
    for (index, button) in popover.buttons.iter().enumerate() {
        if index == selected_index {
            button.container.add_css_class("selected");
        } else {
            button.container.remove_css_class("selected");
        }
    }
}

pub fn execute_power_action(
    index: usize,
    popover: &PowerPopover,
    handler: Arc<ExecutePowerActionHandler>,
) {
    popover.popdown();
    if let Some(action) = PowerAction::from_index(index) {
        if let Err(error) = handler.execute(ExecutePowerActionCommand { action }) {
            tracing::warn!("cannot execute power action {index}: {error}");
        }
    }
}
