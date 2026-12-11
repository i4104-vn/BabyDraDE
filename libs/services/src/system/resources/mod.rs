pub mod cpu;
pub mod disk;
pub mod gpu;
pub mod memory;
pub use cpu::{CpuInfo, CpuReader};
pub use disk::{DiskInfo, DiskReader};
pub use gpu::GpuReader;
pub use memory::{MemoryInfo, MemoryReader};
