use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub(super) struct AppItem {
    pub(super) name: String,
    pub(super) exec: String,
    pub(super) icon: Option<String>,
    pub(super) pkg_name: String,
    pub(super) can_downgrade: bool,
}

#[derive(Clone, Debug)]
pub(super) struct PkgItem {
    pub(super) name: String,
    pub(super) version: String,
    pub(super) can_downgrade: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AppAction {
    Uninstall,
    Downgrade,
}

pub(super) fn scan_desktop_apps() -> Vec<AppItem> {
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }

    let mut apps = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if file_name.starts_with('.') || !file_name.ends_with(".desktop") {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };

            let mut name = String::new();
            let mut exec = String::new();
            let mut icon = None;
            let mut hidden = false;
            let mut in_desktop_entry = false;

            for line in content.lines() {
                let line = line.trim();
                if line.starts_with('[') {
                    in_desktop_entry = line == "[Desktop Entry]";
                    continue;
                }
                if !in_desktop_entry {
                    continue;
                }
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                match key {
                    "Name" => name = value.trim().to_string(),
                    "Exec" => exec = value.trim().to_string(),
                    "Icon" => icon = Some(value.trim().to_string()),
                    "NoDisplay" | "Hidden" => {
                        if value.trim().eq_ignore_ascii_case("true") {
                            hidden = true;
                        }
                    }
                    _ => {}
                }
            }

            if hidden || name.is_empty() {
                continue;
            }
            let pkg_name = name.to_lowercase().replace(' ', "-");
            apps.push(AppItem {
                name,
                exec,
                icon,
                pkg_name,
                can_downgrade: false,
            });
        }
    }
    apps
}

pub(super) fn get_installed_pkgs() -> Vec<PkgItem> {
    let output = match Command::new("pacman").arg("-Qe").output() {
        Ok(output) => output,
        Err(err) => {
            tracing::warn!("failed to run pacman -Qe: {err}");
            return Vec::new();
        }
    };
    if !output.status.success() {
        tracing::warn!("pacman -Qe exited with status {}", output.status);
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?;
            let version = parts.next()?;
            Some(PkgItem {
                name: name.to_string(),
                version: version.to_string(),
                can_downgrade: false,
            })
        })
        .collect()
}

pub(super) fn find_cached_pkg(name: &str) -> Option<PathBuf> {
    let prefix = format!("{name}-");
    let entries = match std::fs::read_dir("/var/cache/pacman/pkg") {
        Ok(entries) => entries,
        Err(err) => {
            tracing::warn!("failed to read pacman cache: {err}");
            return None;
        }
    };
    entries.flatten().map(|entry| entry.path()).find(|path| {
        path.file_name()
            .and_then(|file| file.to_str())
            .is_some_and(|file| file.starts_with(&prefix) && file.ends_with(".pkg.tar.zst"))
    })
}

pub(super) fn run_pacman_action(
    action: AppAction,
    name: &str,
    password: &str,
    on_line: impl Fn(String) + Send + 'static,
) -> Result<(), String> {
    let mut command = Command::new("sudo");
    command.args(["-S", "pacman"]);
    match action {
        AppAction::Uninstall => {
            command.args(["-Rns", "--noconfirm", name]);
        }
        AppAction::Downgrade => {
            let cached = find_cached_pkg(name)
                .ok_or_else(|| format!("No cached package found for '{name}'"))?;
            command.args(["-U", "--noconfirm"]);
            command.arg(cached);
        }
    }

    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            tracing::warn!("failed to spawn pacman action: {err}");
            format!("Failed to start pacman: {err}")
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{password}");
    }

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let out_tx = tx.clone();
    let stdout_reader = std::thread::spawn(move || {
        if let Some(stdout) = stdout {
            for line in BufReader::new(stdout).lines() {
                if let Ok(line) = line {
                    let _ = out_tx.send(line);
                }
            }
        }
    });

    let err_tx = tx.clone();
    let stderr_reader = std::thread::spawn(move || {
        if let Some(stderr) = stderr {
            for line in BufReader::new(stderr).lines() {
                if let Ok(line) = line {
                    let _ = err_tx.send(line);
                }
            }
        }
    });
    drop(tx);

    for line in rx {
        on_line(line);
    }
    let _ = stdout_reader.join();
    let _ = stderr_reader.join();

    let status = child
        .wait()
        .map_err(|err| format!("Failed to wait for pacman: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("pacman exited with status {status}"))
    }
}
