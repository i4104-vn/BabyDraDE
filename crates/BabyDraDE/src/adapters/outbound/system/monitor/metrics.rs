use crate::domain::topbar::{StorageUsage, Temperature};

pub fn important() -> Vec<Temperature> {
    services::system::get_important_temperatures()
        .into_iter()
        .map(|reading| Temperature {
            label: reading.label,
            celsius: reading.celsius,
        })
        .collect()
}

pub fn root_usage() -> Option<StorageUsage> {
    services::system::resources::disk::DiskReader::new("/")
        .read()
        .map(|disk| StorageUsage {
            mount_point: disk.mount_point,
            used_bytes: disk.used_bytes,
            total_bytes: disk.total_bytes,
            used_percent: disk.used_percent,
        })
}
