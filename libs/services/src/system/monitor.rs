use super::{CpuReader, GpuReader, MemoryReader, SystemService};

const MIB_PER_GIB: f64 = 1024.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MonitorSnapshot {
    pub cpu_percent: f64,
    pub ram_percent: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub gpu_percent: f64,
}

/// Lightweight reader that samples only CPU and memory without probing unrelated hardware.
#[derive(Debug, Clone, Default)]
pub struct MonitorReader {
    cpu: CpuReader,
    gpu: GpuReader,
    memory: MemoryReader,
}

impl MonitorReader {
    pub fn new() -> Self {
        Self {
            cpu: CpuReader::new(),
            gpu: GpuReader::new(),
            memory: MemoryReader::new(),
        }
    }

    pub fn read(&mut self) -> MonitorSnapshot {
        let cpu = self.cpu.read();
        let memory = self.memory.read();
        MonitorSnapshot {
            cpu_percent: cpu.usage_percent as f64,
            ram_percent: memory.used_percent as f64,
            ram_used_gb: memory.used_mb() as f64 / MIB_PER_GIB,
            ram_total_gb: memory.total_mb() as f64 / MIB_PER_GIB,
            gpu_percent: self.gpu.read_percent(),
        }
    }
}

pub fn get_monitor_snapshot(sys: &mut SystemService) -> MonitorSnapshot {
    let cpu = sys.cpu_mut().read();
    let memory = sys.memory().read();

    MonitorSnapshot {
        cpu_percent: cpu.usage_percent as f64,
        ram_percent: memory.used_percent as f64,
        ram_used_gb: memory.used_mb() as f64 / MIB_PER_GIB,
        ram_total_gb: memory.total_mb() as f64 / MIB_PER_GIB,
        gpu_percent: sys.gpu().read_percent(),
    }
}
