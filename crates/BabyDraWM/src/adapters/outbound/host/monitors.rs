use crate::application::ports::{DisplayPort, MonitorInfo};
use services::system::display::{self, DisplayMonitorInfo};

pub(crate) struct DisplayAdapter;

impl DisplayPort for DisplayAdapter {
    fn monitors(&self) -> Vec<MonitorInfo> {
        display::list_monitors()
            .into_iter()
            .map(|item| MonitorInfo {
                name: item.name,
                description: item.description,
                width: item.width,
                height: item.height,
                refresh_rate: item.refresh_rate,
                orientation: item.orientation,
                available_resolutions: item.available_resolutions,
                available_rates: item.available_rates,
            })
            .collect()
    }

    fn apply(&self, monitors: &[MonitorInfo]) -> Result<(), String> {
        let payload: Vec<DisplayMonitorInfo> = monitors
            .iter()
            .map(|item| DisplayMonitorInfo {
                name: item.name.clone(),
                description: item.description.clone(),
                width: item.width,
                height: item.height,
                refresh_rate: item.refresh_rate,
                orientation: item.orientation.clone(),
                available_resolutions: item.available_resolutions.clone(),
                available_rates: item.available_rates.clone(),
            })
            .collect();
        display::apply_monitors(&payload)
    }
}
