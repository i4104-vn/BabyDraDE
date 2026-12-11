use super::core::SystemTopbarAdapter;
use crate::adapters::outbound::{clipboard, media};
use crate::application::ports::{
    ClipboardCommandPort, ClipboardReadPort, MediaCommandPort, MediaReadPort, MetricsReadPort,
};
use crate::domain::island::ClipboardEntry;
use crate::domain::topbar::{HostDetails, StorageUsage, SystemMetrics, Temperature};
use services::config::load_clipboard_config;
use services::system::resources::disk::DiskReader;
use services::system::{get_cpu_temperature, get_important_temperatures, HostInfoReader};
use std::process::Command;

impl ClipboardReadPort for SystemTopbarAdapter {
    fn clipboard_revision(&self) -> u64 {
        clipboard::revision()
    }

    fn clipboard_enabled(&self) -> bool {
        load_clipboard_config().enabled
    }

    fn clipboard_history(&self) -> Vec<ClipboardEntry> {
        clipboard::history()
    }

    fn clipboard_max_items(&self) -> usize {
        load_clipboard_config().max_items.max(1)
    }
}

impl ClipboardCommandPort for SystemTopbarAdapter {
    fn copy_clipboard(&self, entry: &ClipboardEntry) {
        clipboard::copy_to_system(entry);
    }
}

impl MediaReadPort for SystemTopbarAdapter {
    fn media_metadata(&self) -> Option<String> {
        media::metadata()
    }

    fn media_artwork(&self, url: &str) -> Option<Vec<u8>> {
        media::artwork(url)
    }
}

impl MediaCommandPort for SystemTopbarAdapter {
    fn control_media(&self, command: &str) {
        let _ = Command::new("playerctl").arg(command).spawn();
    }
}

impl MetricsReadPort for SystemTopbarAdapter {
    fn system_metrics(&self) -> SystemMetrics {
        let mut reader = self
            .monitor_reader
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let snapshot = reader.read();
        SystemMetrics {
            cpu_percent: snapshot.cpu_percent,
            ram_percent: snapshot.ram_percent,
            ram_used_gb: snapshot.ram_used_gb,
            ram_total_gb: snapshot.ram_total_gb,
            gpu_percent: snapshot.gpu_percent,
        }
    }

    fn cpu_temperature(&self) -> Option<f32> {
        get_cpu_temperature()
    }

    fn temperatures(&self) -> Vec<Temperature> {
        get_important_temperatures()
            .into_iter()
            .map(|reading| Temperature {
                label: reading.label,
                celsius: reading.celsius,
            })
            .collect()
    }

    fn host_details(&self) -> HostDetails {
        let info = HostInfoReader::new().read();
        HostDetails {
            hostname: info.uptime.hostname,
            os_name: info.os_name,
            kernel: info.kernel,
            uptime: info.uptime.formatted,
            desktop: info.desktop,
        }
    }

    fn root_usage(&self) -> Option<StorageUsage> {
        DiskReader::new("/").read().map(|disk| StorageUsage {
            mount_point: disk.mount_point,
            used_bytes: disk.used_bytes,
            total_bytes: disk.total_bytes,
            used_percent: disk.used_percent,
        })
    }
}
