use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ANCHORS_DIR: &str = "/etc/ca-certificates/trust-source/anchors";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaCertificate {
    pub name: String,
    pub path: PathBuf,
    pub trusted: bool,
}

pub fn list_ca_certificates() -> Vec<CaCertificate> {
    let mut certs = Vec::new();
    let Ok(entries) = fs::read_dir(ANCHORS_DIR) else {
        return certs;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        certs.push(CaCertificate {
            name,
            path,
            trusted: true,
        });
    }
    certs.sort_by(|a, b| a.name.cmp(&b.name));
    certs
}

pub fn install_ca_certificate(src: &Path) -> Result<(), String> {
    let src_str = src
        .to_str()
        .ok_or_else(|| "Invalid certificate file path".to_string())?;
    let output = Command::new("pkexec")
        .args([
            "sh",
            "-c",
            r#"cp "$1" /etc/ca-certificates/trust-source/anchors/ && update-ca-trust"#,
            "sh",
            src_str,
        ])
        .output()
        .map_err(|err| format!("Failed to execute pkexec: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Authentication cancelled or failed".to_string()
        } else {
            err
        })
    }
}

pub fn remove_ca_certificate(path: &Path) -> Result<(), String> {
    let path_str = path
        .to_str()
        .ok_or_else(|| "Invalid certificate path".to_string())?;
    let output = Command::new("pkexec")
        .args([
            "sh",
            "-c",
            r#"rm -f "$1" && update-ca-trust"#,
            "sh",
            path_str,
        ])
        .output()
        .map_err(|err| format!("Failed to execute pkexec: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Authentication cancelled or failed".to_string()
        } else {
            err
        })
    }
}
