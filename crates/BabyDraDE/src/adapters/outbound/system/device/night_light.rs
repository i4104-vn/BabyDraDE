use std::process::Command;

pub fn active() -> bool {
    let process_running = |name: &str| {
        Command::new("pgrep")
            .arg("-x")
            .arg(name)
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };
    process_running("gammastep") || process_running("wl-gammarelay")
}

pub fn set(enabled: bool) {
    if enabled {
        let _ = Command::new("gammastep")
            .args(["-O", "4500", "-b", "1.0:1.0"])
            .spawn();
    } else {
        let _ = Command::new("pkill").arg("-x").arg("gammastep").status();
    }
}
