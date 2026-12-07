use crate::domain::topbar::HostDetails;
use services::system::HostInfoReader;

pub fn read() -> HostDetails {
    let info = HostInfoReader::new().read();
    HostDetails {
        hostname: info.uptime.hostname,
        os_name: info.os_name,
        kernel: info.kernel,
        uptime: info.uptime.formatted,
        desktop: info.desktop,
    }
}
