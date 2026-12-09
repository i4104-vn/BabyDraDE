use crate::application::ports::TopbarReadPort;
use crate::domain::island::{
    BatteryReading, ConnectedDevice, NetworkSnapshot, NetworkStatus, VolumeState,
};
use crate::domain::topbar::{SystemMetrics, Temperature, TrayItem};
use std::sync::Arc;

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
        let (volume, network, devices, hardware, clipboard) = std::thread::scope(|scope| {
            let volume = scope.spawn(|| self.reader.volume_state());
            let network = scope.spawn(|| self.reader.network_snapshot());
            let devices = scope.spawn(|| self.reader.connected_devices());
            let hardware = scope.spawn(|| {
                (
                    self.reader.battery(),
                    self.reader.ac_online(),
                    self.reader.brightness(),
                )
            });
            let clipboard = scope.spawn(|| {
                (
                    self.reader.clipboard_revision(),
                    self.reader.clipboard_enabled(),
                )
            });
            (
                volume.join().unwrap_or_default(),
                network.join().unwrap_or_default(),
                devices.join().unwrap_or_default(),
                hardware.join().unwrap_or((None, false, 0.0)),
                clipboard.join().unwrap_or((0, false)),
            )
        });

        TopbarPreload {
            volume,
            network,
            bluetooth: devices,
            battery: hardware.0,
            ac_plugged: hardware.1,
            brightness: hardware.2,
            clipboard_revision: clipboard.0,
            clipboard_enabled: clipboard.1,
            ..TopbarPreload::default()
        }
    }

    pub fn execute_control_center(&self) -> TopbarPreload {
        let (volume, network, monitor, battery) = std::thread::scope(|scope| {
            let volume = scope.spawn(|| self.reader.volume_state());
            let network = scope.spawn(|| (self.reader.active_network(), self.reader.vpn_active()));
            let monitor = scope.spawn(|| self.reader.system_metrics());
            let battery = scope.spawn(|| self.reader.battery());
            (
                volume.join().unwrap_or_default(),
                network
                    .join()
                    .unwrap_or_else(|_| (NetworkStatus::disconnected(), false)),
                monitor.join().unwrap_or_default(),
                battery.join().unwrap_or_default(),
            )
        });

        TopbarPreload {
            volume,
            vpn_active: network.1,
            active_network: network.0,
            monitor,
            battery,
            ..TopbarPreload::default()
        }
    }

    pub fn execute_tray(&self) -> TopbarPreload {
        let (cpu_temp, temperatures, tray_items) = std::thread::scope(|scope| {
            let cpu_temp = scope.spawn(|| self.reader.cpu_temperature());
            let temperatures = scope.spawn(|| self.reader.temperatures());
            let tray_items = scope.spawn(|| self.reader.tray_items());
            (
                cpu_temp.join().unwrap_or_default(),
                temperatures.join().unwrap_or_default(),
                tray_items.join().unwrap_or_default(),
            )
        });

        TopbarPreload {
            tray_cpu_temp: cpu_temp,
            tray_temps: temperatures,
            tray_items,
            ..TopbarPreload::default()
        }
    }

    pub fn execute(&self) -> TopbarPreload {
        let (volume, network, devices, hardware, clipboard, metrics, tray_items) =
            std::thread::scope(|scope| {
                let volume = scope.spawn(|| self.reader.volume_state());
                let network = scope.spawn(|| {
                    (
                        self.reader.active_network(),
                        self.reader.network_snapshot(),
                        self.reader.vpn_active(),
                    )
                });
                let devices = scope.spawn(|| self.reader.connected_devices());
                let hardware = scope.spawn(|| {
                    (
                        self.reader.battery(),
                        self.reader.ac_online(),
                        self.reader.brightness(),
                    )
                });
                let clipboard = scope.spawn(|| {
                    (
                        self.reader.clipboard_revision(),
                        self.reader.clipboard_enabled(),
                    )
                });
                let metrics = scope.spawn(|| {
                    (
                        self.reader.system_metrics(),
                        self.reader.cpu_temperature(),
                        self.reader.temperatures(),
                    )
                });
                let tray_items = scope.spawn(|| self.reader.tray_items());
                (
                    volume.join().unwrap_or_default(),
                    network.join().unwrap_or_else(|_| {
                        (
                            NetworkStatus::disconnected(),
                            NetworkSnapshot::disconnected(),
                            false,
                        )
                    }),
                    devices.join().unwrap_or_default(),
                    hardware.join().unwrap_or((None, false, 0.0)),
                    clipboard.join().unwrap_or((0, false)),
                    metrics.join().unwrap_or_default(),
                    tray_items.join().unwrap_or_default(),
                )
            });

        TopbarPreload {
            volume,
            vpn_active: network.2,
            active_network: network.0,
            network: network.1,
            bluetooth: devices,
            battery: hardware.0,
            ac_plugged: hardware.1,
            brightness: hardware.2,
            clipboard_revision: clipboard.0,
            clipboard_enabled: clipboard.1,
            monitor: metrics.0,
            tray_cpu_temp: metrics.1,
            tray_temps: metrics.2,
            tray_items,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryTopbarAdapter;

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
}
