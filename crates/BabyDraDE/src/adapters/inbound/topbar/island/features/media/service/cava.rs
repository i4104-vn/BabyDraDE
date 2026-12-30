use common::constants::shell::cava::CAVA_SPAWN_RETRY_DELAY;
use common::enums::{CavaMode, PlaybackState};
use services::cava::{is_program_available, CavaConfig, CavaService, SpectrumFrame};
use std::time::Instant;

#[derive(Debug)]
pub struct CavaSource {
    config: CavaConfig,
    mode: CavaMode,
    service: Option<CavaService>,
    levels: Vec<f32>,
    latest_frame: Option<SpectrumFrame>,
    last_spawn_attempt: Option<Instant>,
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
            mode: CavaMode::Undecided,
            service: None,
            levels: Vec::new(),
            latest_frame: None,
            last_spawn_attempt: None,
        }
    }

    #[cfg(test)]
    pub fn with_config(config: CavaConfig) -> Self {
        Self {
            config,
            mode: CavaMode::Undecided,
            service: None,
            levels: Vec::new(),
            latest_frame: None,
            last_spawn_attempt: None,
        }
    }

    pub fn poll(&mut self, playback: PlaybackState, target_bars: usize) {
        if playback == PlaybackState::Paused {
            self.stop();
            return;
        }
        match self.mode {
            CavaMode::Undecided => {
                if is_program_available(self.config.program()) {
                    self.mode = CavaMode::Cava;
                } else {
                    tracing::warn!(concat!(
                        "cava is not installed; using fallback animation ",
                        "for the island music visualizer"
                    ));
                    self.mode = CavaMode::Fallback;
                    return;
                }
            }
            CavaMode::Fallback => return,
            CavaMode::Cava => {}
        }
        if self.levels.len() != target_bars {
            self.levels = vec![0.0; target_bars];
        }
        if self.service.is_none() {
            let due = self
                .last_spawn_attempt
                .is_none_or(|attempt| attempt.elapsed() >= CAVA_SPAWN_RETRY_DELAY);
            if due {
                self.last_spawn_attempt = Some(Instant::now());
                match CavaService::spawn(self.config.clone()) {
                    Ok(service) => self.service = Some(service),
                    Err(error) => {
                        tracing::warn!(
                            concat!(
                                "failed to start installed cava; ",
                                "visualizer bars stay idle until retry: {}"
                            ),
                            error
                        );
                    }
                }
            }
        }
        let frame = self.service.as_ref().and_then(CavaService::latest);
        if let Some(frame) = frame {
            self.latest_frame = Some(frame.clone());
            self.levels = frame.downsampled(target_bars);
            return;
        }
        if self
            .service
            .as_ref()
            .is_some_and(|service| !service.is_running())
        {
            self.service = None;
            self.levels.fill(0.0);
            self.latest_frame = None;
        }
    }

    #[must_use]
    pub fn cached_levels(&self) -> Option<&[f32]> {
        match self.mode {
            CavaMode::Cava => Some(&self.levels),
            CavaMode::Undecided | CavaMode::Fallback => None,
        }
    }

    pub fn levels_for(&self, target_bars: usize) -> Option<Vec<f32>> {
        match self.mode {
            CavaMode::Cava => self
                .latest_frame
                .as_ref()
                .map(|frame| frame.downsampled(target_bars)),
            CavaMode::Undecided | CavaMode::Fallback => None,
        }
    }

    fn stop(&mut self) {
        self.service = None;
        self.levels.clear();
        self.latest_frame = None;
        self.mode = CavaMode::Undecided;
        self.last_spawn_attempt = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{CavaSource, SpectrumFrame};
    use common::enums::{CavaMode, PlaybackState};
    use services::cava::CavaConfig;
    #[cfg(unix)]
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    #[test]
    fn stopped_source_reports_no_levels() {
        let mut source = CavaSource::new();
        source.poll(PlaybackState::Paused, 4);
        assert_eq!(source.cached_levels(), None);
        assert_eq!(source.mode, CavaMode::Undecided);
    }

    #[test]
    fn levels_for_resamples_the_latest_cava_frame() {
        let mut source = CavaSource::new();
        source.mode = CavaMode::Cava;
        source.latest_frame = Some(SpectrumFrame::new(vec![0.0, 1.0, 0.5, 0.5]));

        assert_eq!(source.levels_for(2), Some(vec![0.5, 0.5]));
    }

    #[test]
    fn missing_cava_selects_fallback_until_playback_stops() {
        let mut builder = CavaConfig::builder();
        builder.program("/nonexistent/babydra-cava-missing");
        let config = builder.build().expect("build config");
        let mut source = CavaSource::with_config(config);
        source.poll(PlaybackState::Playing, 4);
        assert_eq!(
            source.mode,
            CavaMode::Fallback,
            "missing cava must select the fallback animation"
        );
        assert_eq!(source.cached_levels(), None);
        source.poll(PlaybackState::Paused, 4);
        assert_eq!(
            source.mode,
            CavaMode::Undecided,
            "stopping playback must re-detect cava next time"
        );
    }

    #[cfg(unix)]
    fn write_fake_cava(dir: &std::path::Path, lines: &[&str]) -> PathBuf {
        let script_path = dir.join("fake-cava");
        let mut script = std::fs::File::create(&script_path).expect("create fake cava");
        writeln!(script, "#!/bin/sh").expect("write fake cava");
        for line in lines {
            writeln!(script, "{line}").expect("write fake cava");
        }
        drop(script);
        let mut permissions = std::fs::metadata(&script_path)
            .expect("fake cava metadata")
            .permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script_path, permissions).expect("chmod fake cava");
        for _ in 0..100 {
            let warmed = std::process::Command::new(&script_path)
                .arg("-v")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
            if warmed {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        script_path
    }

    #[cfg(unix)]
    fn fake_cava_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "babydra-cava-source-{name}-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create fake cava dir");
        dir
    }

    #[cfg(unix)]
    #[test]
    fn installed_cava_reports_idle_levels_instead_of_fallback_when_it_exits() {
        let dir = fake_cava_dir("exits");
        let script_path =
            write_fake_cava(&dir, &["if [ \"$1\" = \"-v\" ]; then exit 0; fi", "exit 1"]);
        let mut builder = CavaConfig::builder();
        builder
            .program(script_path.to_string_lossy().into_owned())
            .bars(3)
            .config_path(Some(dir.join("cava.conf")));
        let config = builder.build().expect("build config");
        let mut source = CavaSource::with_config(config);

        source.poll(PlaybackState::Playing, 3);
        assert_eq!(
            source.mode,
            CavaMode::Cava,
            "installed cava must stay selected even when it fails to run"
        );
        assert_eq!(source.cached_levels(), Some([0.0, 0.0, 0.0].as_slice()));

        std::thread::sleep(Duration::from_millis(50));
        source.poll(PlaybackState::Playing, 3);
        assert_eq!(source.mode, CavaMode::Cava);
        assert_eq!(source.cached_levels(), Some([0.0, 0.0, 0.0].as_slice()));

        source.poll(PlaybackState::Paused, 3);
        assert_eq!(source.cached_levels(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn source_downsamples_frames_from_fake_cava() {
        let dir = fake_cava_dir("frames");
        let script_path = write_fake_cava(&dir, &["printf '0;250;500;1000;\\n'"]);
        let mut builder = CavaConfig::builder();
        builder
            .program(script_path.to_string_lossy().into_owned())
            .bars(4)
            .config_path(Some(dir.join("cava.conf")));
        let config = builder.build().expect("build config");
        let mut source = CavaSource::with_config(config);

        let deadline = Instant::now() + Duration::from_secs(5);
        while source.cached_levels() != Some([0.125, 0.75].as_slice()) && Instant::now() < deadline
        {
            source.poll(PlaybackState::Playing, 2);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(source.cached_levels(), Some([0.125, 0.75].as_slice()));

        source.poll(PlaybackState::Paused, 2);
        assert_eq!(source.cached_levels(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
