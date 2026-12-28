use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn read_hosts_file() -> Result<String, std::io::Error> {
    fs::read_to_string("/etc/hosts")
}

pub fn save_hosts_file(content: &str) -> Result<(), String> {
    let mut child = Command::new("pkexec")
        .arg("sh")
        .arg("-c")
        .arg("cat > /etc/hosts")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Failed to execute pkexec: {err}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        let _ = stdin.flush();
    }

    let output = child
        .wait_with_output()
        .map_err(|err| format!("Failed to wait for process: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err_msg = String::from_utf8_lossy(&output.stderr);
        Err(if err_msg.trim().is_empty() {
            "Authentication cancelled or permission denied".to_string()
        } else {
            err_msg.trim().to_string()
        })
    }
}
