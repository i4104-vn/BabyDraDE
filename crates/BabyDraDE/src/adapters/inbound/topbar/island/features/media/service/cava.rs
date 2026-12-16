use services::cava::{CavaConfig, CavaService};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct CavaSource {
    config: CavaConfig,
    service: Option<CavaService>,
    levels: Vec<f32>,
    unavailable: bool,
}

impl Default for CavaSource {
    fn default() -> Self {
        Self::new()
    }
}

impl CavaSource {
    pub fn new() -> Self {
        Self {
            config: CavaConfig::default(),
            service: None,
            levels: Vec::new(),
            unavailable: false,
        }
    }

    #[cfg(test)]
    pub fn with_config(config: CavaConfig) -> Self {
        Self {
            config,
            service: None,
            levels: Vec::new(),
            unavailable: false,
        }
    }

    pub fn poll(&mut self, playing: bool, target_bars: usize) {
        if !playing {
            self.stop();
            return;
        }
        if self.service.is_none() && !self.unavailable {
            match CavaService::spawn(self.config.clone()) {
                Ok(service) => self.service = Some(service),
                Err(error) => {
                    tracing::warn!(
                        "cava visualizer unavailable; using fallback animation: {error}"
                    );
                    self.unavailable = true;
                }
            }
        }
        let frame = self.service.as_ref().and_then(CavaService::latest);
        if let Some(frame) = frame {
            self.levels = frame.downsampled(target_bars);
            return;
        }
        if self
            .service
            .as_ref()
            .is_some_and(|service| !service.is_running())
        {
            self.service = None;
            self.levels.clear();
            self.unavailable = true;
        }
    }

    pub fn cached_levels(&self) -> Option<Vec<f32>> {
        if self.levels.is_empty() {
            None
        } else {
            Some(self.levels.clone())
        }
    }

    fn stop(&mut self) {
        self.service = None;
        self.levels.clear();
        self.unavailable = false;
    }
}

pub fn spawn_cava_source() -> Rc<RefCell<CavaSource>> {
    Rc::new(RefCell::new(CavaSource::new()))
}

#[cfg(test)]
mod tests {
    use super::CavaSource;
    use services::cava::CavaConfig;
    #[cfg(unix)]
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    #[test]
    fn stopped_source_reports_no_levels() {
        let mut source = CavaSource::new();
        source.poll(false, 4);
        assert_eq!(source.cached_levels(), None);
        assert!(!source.unavailable);
    }

    #[test]
    fn missing_cava_marks_unavailable_until_playback_stops() {
        let config = CavaConfig {
            program: "/nonexistent/babydra-cava-missing".to_string(),
            ..CavaConfig::default()
        };
        let mut source = CavaSource::with_config(config);
        source.poll(true, 4);
        assert!(
            source.unavailable,
            "missing cava must be marked unavailable"
        );
        assert_eq!(source.cached_levels(), None);
        source.poll(false, 4);
        assert!(
            !source.unavailable,
            "stopping playback must retry next time"
        );
    }

    #[cfg(unix)]
    #[test]
    fn source_downsamples_frames_from_fake_cava() {
        let dir =
            std::env::temp_dir().join(format!("babydra-cava-source-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create fake cava dir");
        let script_path = dir.join("fake-cava");
        let mut script = std::fs::File::create(&script_path).expect("create fake cava");
        writeln!(script, "#!/bin/sh").expect("write fake cava");
        writeln!(script, "printf '0;250;500;1000;\\n'").expect("write fake cava");
        drop(script);
        let mut permissions = std::fs::metadata(&script_path)
            .expect("fake cava metadata")
            .permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script_path, permissions).expect("chmod fake cava");

        let config = CavaConfig {
            program: script_path.to_string_lossy().into_owned(),
            bars: 4,
            config_path: Some(dir.join("cava.conf")),
            ..CavaConfig::default()
        };
        let mut source = CavaSource::with_config(config);

        let deadline = Instant::now() + Duration::from_secs(5);
        while source.cached_levels().is_none() && Instant::now() < deadline {
            source.poll(true, 2);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(source.cached_levels(), Some(vec![0.125, 0.75]));

        source.poll(false, 2);
        assert_eq!(source.cached_levels(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
