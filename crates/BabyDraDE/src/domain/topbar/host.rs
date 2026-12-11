#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostDetails {
    pub hostname: String,
    pub os_name: String,
    pub kernel: String,
    pub uptime: String,
    pub desktop: String,
}
