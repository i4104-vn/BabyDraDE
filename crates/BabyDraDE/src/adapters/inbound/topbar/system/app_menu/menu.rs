use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::protocol::ActiveWindowInfo as ActiveWindow;
use common::protocol::WindowAction;
use gtk4::Button;
use std::sync::Arc;
use ui_kit::overlay::context_menu::ContextMenu;

pub fn show_window_action_menu(
    anchor: &Button,
    info: &ActiveWindow,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    if info.is_empty() {
        return;
    }

    let display_title = reader.app_display_name(info);
    let app_id_close = info.app_id.clone();
    let title_close = info.title.clone();
    let minimize_commands = commands.clone();
    let maximize_commands = commands.clone();
    let fullscreen_commands = commands.clone();
    let close_commands = commands;

    let menu = ContextMenu::new(anchor)
        .item_sensitive(&display_title, "info", false, || {})
        .separator()
        .item("Minimize Window", "eye-off", move || {
            minimize_commands.request_window_action(WindowAction::Minimize);
        })
        .item("Maximize Window", "square", move || {
            maximize_commands.request_window_action(WindowAction::Maximize);
        })
        .item("Toggle Fullscreen", "display", move || {
            fullscreen_commands.request_window_action(WindowAction::Fullscreen);
        })
        .separator()
        .item("Close Window", "close", move || {
            close_commands.close_window(&app_id_close, &title_close);
        });
    menu.popup();
}
