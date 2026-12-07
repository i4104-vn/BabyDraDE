use crate::adapters::inbound::topbar::island::features::recording::models::{
    RecordingArea, RecordingConfig, RecordingMode,
};
use crate::adapters::inbound::topbar::island::ui::IslandPopover;
use crate::application::ports::{DesktopPort, RecordingPort};
use common::threading;
use gtk4::Label;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub fn open_recordings_dir_action(recording: &dyn RecordingPort, desktop: &dyn DesktopPort) {
    desktop.open_target(&recording.recordings_directory());
}

pub fn select_recording_area_action(
    popover: &IslandPopover,
    area_label: &Label,
    config: &Rc<RefCell<RecordingConfig>>,
    recording: Arc<dyn RecordingPort>,
) {
    popover.popdown();

    let (sender, receiver) = tokio::sync::oneshot::channel::<Option<String>>();
    let _ = threading::spawn_named("babydra-recording-area-select", move || {
        let result = recording.select_geometry();
        let _ = sender.send(result);
    });

    let popover = popover.clone();
    let area_label = area_label.clone();
    let config = config.clone();

    glib::MainContext::default().spawn_local(async move {
        if let Ok(Some(geometry)) = receiver.await {
            area_label.set_text(&geometry);
            let numbers: Vec<i32> = geometry
                .split_whitespace()
                .flat_map(|part| part.split(','))
                .filter_map(|value| value.parse::<i32>().ok())
                .collect();
            if numbers.len() >= 4 {
                config.borrow_mut().mode = RecordingMode::Area(RecordingArea {
                    x: numbers[0],
                    y: numbers[1],
                    width: numbers[2],
                    height: numbers[3],
                });
            } else {
                config.borrow_mut().mode = RecordingMode::Window(geometry);
            }
        }
        let still_area = matches!(config.borrow().mode, RecordingMode::Area(_));
        if still_area && popover.root().is_some() {
            popover.popup();
        }
    });
}
