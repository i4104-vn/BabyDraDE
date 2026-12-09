use crate::application::ports::TopbarReadPort;
use crate::domain::island::{
    BatteryReading, ConnectedDevice, NetworkSnapshot, NetworkStatus, VolumeState,
};
use crate::domain::topbar::{SystemMetrics, Temperature, TrayItem};
use common::constants::topbar::TOPBAR_PRELOAD_TASK_TIMEOUT;
use common::threading;
use std::sync::{mpsc, Arc};
use std::time::Instant;

fn spawn_task<T, F>(work: F) -> mpsc::Receiver<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let _ = threading::spawn_named("babydra-topbar-preload-task", move || {
        let _ = sender.send(work());
    });
    receiver
}

fn collect_task<T>(receiver: mpsc::Receiver<T>, deadline: Instant, fallback: T) -> T {
    let remaining = deadline.saturating_duration_since(Instant::now());
    receiver.recv_timeout(remaining).unwrap_or(fallback)
}

#[derive(Debug, Clone, Default)]
pub struct TopbarPreload {
    pub volume: VolumeState,
    pub vpn_active: bool,
    pub active_network: NetworkStatus,
    pub network: NetworkSnapshot,
    pub bluetooth: Vec<ConnectedDevice>,
    pub battery: Option<BatteryReading>,
    pub ac_plugged: bool,
    pub brightness: f64,
    pub clipboard_revision: u64,
    pub clipboard_enabled: bool,
    pub monitor: SystemMetrics,
    pub tray_cpu_temp: Option<f32>,
    pub tray_temps: Vec<Temperature>,
    pub tray_items: Vec<TrayItem>,
}

pub struct TopbarQueryHandler {
    reader: Arc<dyn TopbarReadPort>,
}

impl TopbarQueryHandler {
    pub fn new(reader: Arc<dyn TopbarReadPort>) -> Self {
        Self { reader }
    }

    pub fn execute_island(&self) -> TopbarPreload {
        let deadline = Instant::now() + TOPBAR_PRELOAD_TASK_TIMEOUT;
        let volume = spawn_task({
            let reader = self.reader.clone();
            move || reader.volume_state()
        });
        let network = spawn_task({
            let reader = self.reader.clone();
            move || reader.network_snapshot()
        });
        let devices = spawn_task({
            let reader = self.reader.clone();
            move || reader.connected_devices()
        });
        let hardware = spawn_task({
            let reader = self.reader.clone();
            move || (reader.battery(), reader.ac_online(), reader.brightness())
        });
        let clipboard = spawn_task({
            let reader = self.reader.clone();
            move || (reader.clipboard_revision(), reader.clipboard_enabled())
        });

        let hardware = collect_task(hardware, deadline, (None, false, 0.0));
        let clipboard = collect_task(clipboard, deadline, (0, false));

        TopbarPreload {
            volume: collect_task(volume, deadline, VolumeState::default()),
            network: collect_task(network, deadline, NetworkSnapshot::disconnected()),
            bluetooth: collect_task(devices, deadline, Vec::new()),
            battery: hardware.0,
            ac_plugged: hardware.1,
            brightness: hardware.2,
            clipboard_revision: clipboard.0,
            clipboard_enabled: clipboard.1,
            ..TopbarPreload::default()
        }
    }

    pub fn execute_system(&self) -> TopbarPreload {
        let deadline = Instant::now() + TOPBAR_PRELOAD_TASK_TIMEOUT;
        let volume = spawn_task({
            let reader = self.reader.clone();
            move || reader.volume_state()
        });
        let network = spawn_task({
            let reader = self.reader.clone();
            move || (reader.active_network(), reader.vpn_active())
        });
        let monitor = spawn_task({
            let reader = self.reader.clone();
            move || reader.system_metrics()
        });
        let battery = spawn_task({
            let reader = self.reader.clone();
            move || reader.battery()
        });

        let network = collect_task(network, deadline, (NetworkStatus::disconnected(), false));

        TopbarPreload {
            volume: collect_task(volume, deadline, VolumeState::default()),
            vpn_active: network.1,
            active_network: network.0,
            monitor: collect_task(monitor, deadline, SystemMetrics::default()),
            battery: collect_task(battery, deadline, None),
            ..TopbarPreload::default()
        }
    }

    pub fn execute_tray(&self) -> TopbarPreload {
        let deadline = Instant::now() + TOPBAR_PRELOAD_TASK_TIMEOUT;
        let cpu_temp = spawn_task({
            let reader = self.reader.clone();
            move || reader.cpu_temperature()
        });
        let temperatures = spawn_task({
            let reader = self.reader.clone();
            move || reader.temperatures()
        });
        let tray_items = spawn_task({
            let reader = self.reader.clone();
            move || reader.tray_items()
        });

        TopbarPreload {
            tray_cpu_temp: collect_task(cpu_temp, deadline, None),
            tray_temps: collect_task(temperatures, deadline, Vec::new()),
            tray_items: collect_task(tray_items, deadline, Vec::new()),
            ..TopbarPreload::default()
        }
    }

    pub fn execute(&self) -> TopbarPreload {
        let deadline = Instant::now() + TOPBAR_PRELOAD_TASK_TIMEOUT;
        let volume = spawn_task({
            let reader = self.reader.clone();
            move || reader.volume_state()
        });
        let network = spawn_task({
            let reader = self.reader.clone();
            move || {
                (
                    reader.active_network(),
                    reader.network_snapshot(),
                    reader.vpn_active(),
                )
            }
        });
        let devices = spawn_task({
            let reader = self.reader.clone();
            move || reader.connected_devices()
        });
        let hardware = spawn_task({
            let reader = self.reader.clone();
            move || (reader.battery(), reader.ac_online(), reader.brightness())
        });
        let clipboard = spawn_task({
            let reader = self.reader.clone();
            move || (reader.clipboard_revision(), reader.clipboard_enabled())
        });
        let metrics = spawn_task({
            let reader = self.reader.clone();
            move || {
                (
                    reader.system_metrics(),
                    reader.cpu_temperature(),
                    reader.temperatures(),
                )
            }
        });
        let tray_items = spawn_task({
            let reader = self.reader.clone();
            move || reader.tray_items()
        });

        let network = collect_task(
            network,
            deadline,
            (
                NetworkStatus::disconnected(),
                NetworkSnapshot::disconnected(),
                false,
            ),
        );
        let hardware = collect_task(hardware, deadline, (None, false, 0.0));
        let clipboard = collect_task(clipboard, deadline, (0, false));
        let metrics = collect_task(
            metrics,
            deadline,
            (SystemMetrics::default(), None, Vec::new()),
        );

        TopbarPreload {
            volume: collect_task(volume, deadline, VolumeState::default()),
            vpn_active: network.2,
            active_network: network.0,
            network: network.1,
            bluetooth: collect_task(devices, deadline, Vec::new()),
            battery: hardware.0,
            ac_plugged: hardware.1,
            brightness: hardware.2,
            clipboard_revision: clipboard.0,
            clipboard_enabled: clipboard.1,
            monitor: metrics.0,
            tray_cpu_temp: metrics.1,
            tray_temps: metrics.2,
            tray_items: collect_task(tray_items, deadline, Vec::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryTopbarAdapter;
    use std::time::Duration;

    #[test]
    fn collects_topbar_preload_snapshot() {
        let adapter = Arc::new(InMemoryTopbarAdapter::default());
        *adapter.volume.lock().unwrap() = VolumeState::new(65.0, false);
        *adapter.vpn_active.lock().unwrap() = true;
        *adapter.brightness.lock().unwrap() = 80.0;
        *adapter.clipboard_enabled.lock().unwrap() = true;

        let handler = TopbarQueryHandler::new(adapter);
        let preload = handler.execute();

        assert_eq!(preload.volume.volume(), 65.0);
        assert!(preload.vpn_active);
        assert_eq!(preload.brightness, 80.0);
        assert!(preload.clipboard_enabled);
    }

    #[test]
    fn collect_task_returns_fallback_after_deadline() {
        let receiver = spawn_task(|| {
            std::thread::sleep(Duration::from_secs(5));
            42
        });
        let deadline = Instant::now() + Duration::from_millis(50);

        let started = Instant::now();
        let value = collect_task(receiver, deadline, 7);

        assert_eq!(value, 7, "timed-out task should fall back");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "collecting a timed-out task took {:?}",
            started.elapsed()
        );
    }
}
