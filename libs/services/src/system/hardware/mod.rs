pub mod backlight;
pub mod battery;
pub mod specs;
pub mod thermal;
pub use backlight::{BacklightInfo, BacklightReader};
pub use battery::{BatteryInfo, BatteryReader, BatteryStatus};
pub use specs::{read_cpu_model, read_graphics, read_max_cpu_frequency};
pub use thermal::{ThermalInfo, ThermalReader, ThermalZone};
