use crate::domain::island::BatteryReading;
use crate::domain::topbar::{HostDetails, StorageUsage, SystemMetrics, Temperature};

pub trait MetricsReadPort: Send + Sync {
    fn system_metrics(&self) -> SystemMetrics;
    fn cpu_temperature(&self) -> Option<f32>;
    fn temperatures(&self) -> Vec<Temperature>;
    fn host_details(&self) -> HostDetails;
    fn root_usage(&self) -> Option<StorageUsage>;
}

pub trait BatteryReadPort: Send + Sync {
    fn battery(&self) -> Option<BatteryReading>;
    fn ac_online(&self) -> bool;
}
