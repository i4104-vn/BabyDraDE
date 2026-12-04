use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvVar {
    pub key: String,
    pub value: String,
}

pub fn env_file_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    home.join(".config")
        .join("environment.d")
        .join("babydra.conf")
}

fn parse_env_file(path: &PathBuf, out: &mut Vec<EnvVar>) {
    let Ok(file) = fs::File::open(path) else {
        return;
    };
    let reader = BufReader::new(file);
    for line in reader.lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let clean = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim();
        if let Some((k, v)) = clean.split_once('=') {
            let key = k.trim().to_string();
            let value = v.trim().trim_matches('"').to_string();
            if !key.is_empty() {
                out.push(EnvVar { key, value });
            }
        }
    }
}

pub fn load_env_vars() -> Vec<EnvVar> {
    let path = env_file_path();
    let mut result = Vec::new();
    if path.exists() {
        parse_env_file(&path, &mut result);
        return result;
    }

    if let Some(dir) = path.parent() {
        if let Ok(entries) = fs::read_dir(dir) {
            let mut confs: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("conf"))
                .collect();
            confs.sort();
            for conf in confs {
                parse_env_file(&conf, &mut result);
            }
        }
    }

    if result.is_empty() {
        for key in ["XCURSOR_THEME", "XCURSOR_SIZE"] {
            if let Ok(value) = std::env::var(key) {
                if !value.trim().is_empty() {
                    result.push(EnvVar {
                        key: key.to_string(),
                        value,
                    });
                }
            }
        }
    }

    result
}

pub fn save_env_vars(vars: &[EnvVar]) -> io::Result<()> {
    let path = env_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(&path)?;
    for var in vars {
        let key = var.key.trim();
        if key.is_empty() {
            continue;
        }
        writeln!(file, "{key}={}", var.value.trim())?;
    }
    file.flush()
}
