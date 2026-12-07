use crate::application::ports::CapturePort;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct SystemCaptureAdapter;

impl CapturePort for SystemCaptureAdapter {
    fn capture(&self, output: Option<&str>, index: u32) -> Option<PathBuf> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let prefix = format!("babydra-lock-{}-{index}-{nonce}", std::process::id());
        let raw_path = std::env::temp_dir().join(format!("{prefix}-raw.png"));

        let mut grim = std::process::Command::new("grim");
        if let Some(output) = output {
            grim.args(["-o", output]);
        }
        let captured = grim
            .args(["-t", "png", "-l", "1"])
            .arg(&raw_path)
            .status()
            .map(|status| status.success())
            .unwrap_or(false);

        if captured {
            Some(raw_path)
        } else {
            let _ = std::fs::remove_file(raw_path);
            None
        }
    }

    fn remove(&self, path: &Path) {
        let _ = std::fs::remove_file(path);
    }
}
