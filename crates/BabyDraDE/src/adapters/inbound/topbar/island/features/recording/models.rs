use crate::adapters::inbound::topbar::island::features::recording::ui::RecordingButtonWidget;
use crate::adapters::inbound::topbar::island::ui::IslandPopover;
use crate::application::ports::{DesktopPort, RecordingPort};
use crate::domain::island::RecordingConfig;
use gtk4::{Button, DropDown, Label, Switch};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub struct PopoverActionsContext {
    pub recording: Arc<dyn RecordingPort>,
    pub desktop: Arc<dyn DesktopPort>,
    pub popover: IslandPopover,
    pub config: Rc<RefCell<RecordingConfig>>,
    pub mode_combo: DropDown,
    pub output_dropdown: DropDown,
    pub display_output_row: gtk4::Box,
    pub output_names: Vec<String>,
    pub area_row: gtk4::Box,
    pub area_label: Label,
    pub area_button: Button,
    pub resolution: DropDown,
    pub framerate: DropDown,
    pub format: DropDown,
    pub hdr: Switch,
    pub audio: Switch,
    pub audio_device_row: gtk4::Box,
    pub audio_device: DropDown,
    pub audio_device_names: Vec<String>,
    pub codec: DropDown,
    pub start_button: Button,
    pub open_folder: Button,
    pub btn_pause: RecordingButtonWidget,
    pub btn_stop: RecordingButtonWidget,
    pub btn_mute_audio: RecordingButtonWidget,
    pub btn_mute_mic: RecordingButtonWidget,
    pub timer_label: Label,
    pub settings: gtk4::Box,
    pub action_row: gtk4::Box,
    pub live_row: gtk4::Box,
    pub status_badge: Label,
}
