use services::system::hardware::{read_cpu_model, read_graphics};
use services::system::{HostInfoReader, MemoryReader};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SystemInfo {
    pub(crate) os_name: String,
    pub(crate) version: String,
    pub(crate) kernel: String,
    pub(crate) hostname: String,
    pub(crate) uptime: String,
    pub(crate) cpu_model: String,
    pub(crate) memory: String,
    pub(crate) graphics: String,
    pub(crate) architecture: String,
}

impl SystemInfo {
    pub(crate) fn read() -> Self {
        let host = HostInfoReader::new().read();
        let total_bytes = MemoryReader::new().read().total_bytes;

        Self {
            os_name: host.os_name,
            version: host.version,
            kernel: host.kernel,
            hostname: host.uptime.hostname,
            uptime: host.uptime.formatted,
            cpu_model: read_cpu_model(),
            memory: format_memory(total_bytes),
            graphics: read_graphics(),
            architecture: std::env::consts::ARCH.to_string(),
        }
    }
}

fn format_memory(total_bytes: u64) -> String {
    let gib = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    format!("{gib:.1} GB")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_memory_renders_gibibytes_with_one_decimal() {
        assert_eq!(format_memory(0), "0.0 GB");
        assert_eq!(format_memory(1_610_612_736), "1.5 GB");
        assert_eq!(format_memory(8_589_934_592), "8.0 GB");
    }
}
