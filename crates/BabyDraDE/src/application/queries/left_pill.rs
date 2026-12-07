use crate::application::ports::TopbarReadPort;
use crate::domain::topbar::{ActiveWindow, HostDetails};
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct LeftPillPreload {
    pub active_window: Option<ActiveWindow>,
    pub active_app_name: String,
    pub host_details: HostDetails,
}

pub struct LeftPillQueryHandler {
    reader: Arc<dyn TopbarReadPort>,
}

impl LeftPillQueryHandler {
    pub fn new(reader: Arc<dyn TopbarReadPort>) -> Self {
        Self { reader }
    }

    pub fn execute(&self) -> LeftPillPreload {
        let active_window = self.reader.active_window();
        let active_app_name = active_window
            .as_ref()
            .map_or_else(String::new, |window| self.reader.app_display_name(window));
        LeftPillPreload {
            active_window,
            active_app_name,
            host_details: self.reader.host_details(),
        }
    }
}
