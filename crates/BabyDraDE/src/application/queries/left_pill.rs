use crate::application::ports::{MetricsReadPort, WindowReadPort};
use crate::domain::topbar::{HostDetails, ProcessUsage};
use common::protocol::ActiveWindowInfo;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct LeftPillPreload {
    pub active_window: Option<ActiveWindowInfo>,
    pub active_app_name: String,
    pub process_usage: Option<ProcessUsage>,
    pub host_details: HostDetails,
}

pub struct LeftPillQueryHandler {
    windows: Arc<dyn WindowReadPort>,
    metrics: Arc<dyn MetricsReadPort>,
}

impl LeftPillQueryHandler {
    pub fn new(windows: Arc<dyn WindowReadPort>, metrics: Arc<dyn MetricsReadPort>) -> Self {
        Self { windows, metrics }
    }

    pub fn execute(&self) -> LeftPillPreload {
        let active_window = self.windows.active_window();
        let active_app_name = active_window
            .as_ref()
            .map_or_else(String::new, |window| self.windows.app_display_name(window));
        let process_usage = active_window
            .as_ref()
            .and_then(|window| window.process_id)
            .and_then(|pid| self.windows.process_usage(pid));
        LeftPillPreload {
            active_window,
            active_app_name,
            process_usage,
            host_details: self.metrics.host_details(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryTopbarAdapter;

    #[test]
    fn loads_active_window_and_host_details() {
        let adapter = Arc::new(InMemoryTopbarAdapter::default());
        *adapter.active_window.lock().unwrap() = Some(ActiveWindowInfo {
            app_id: "kitty".to_string(),
            title: "Shell".to_string(),
            process_id: Some(42),
        });
        *adapter.host_details.lock().unwrap() = HostDetails {
            hostname: "babydra".to_string(),
            ..HostDetails::default()
        };

        let handler = LeftPillQueryHandler::new(adapter.clone(), adapter);
        let preload = handler.execute();

        assert_eq!(preload.active_app_name, "kitty");
        assert_eq!(preload.host_details.hostname, "babydra");
    }
}
