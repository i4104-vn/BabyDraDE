use super::config::CavaConfig;
use super::error::CavaError;
use super::frame::SpectrumFrame;
use common::constants::shell::cava::CAVA_PROGRAM;
use common::threading::{spawn_worker, StopReceiver, WorkerHandle};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

#[must_use]
pub fn is_program_available(program: &str) -> bool {
    if program.trim().is_empty() {
        return false;
    }
    Command::new(program)
        .arg("-v")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

#[must_use]
pub fn is_available() -> bool {
    is_program_available(CAVA_PROGRAM)
}

#[derive(Debug)]
pub struct CavaService {
    config: CavaConfig,
    frames: Receiver<SpectrumFrame>,
    child: Mutex<Option<Child>>,
    pid: u32,
    finished: Arc<AtomicBool>,
    worker: Option<WorkerHandle>,
}

impl CavaService {
    pub fn spawn(config: CavaConfig) -> Result<Self, CavaError> {
        config.validate()?;
        let config_path = config.resolved_config_path()?;
        let mut child = Command::new(config.program())
            .arg("-p")
            .arg(&config_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let pid = child.id();
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CavaError::Io("cava stdout was not captured".to_string()));
        };
        let expected_bars = if config.config_path().is_some() {
            None
        } else {
            Some(config.bars())
        };
        let options = ReaderOptions {
            bar_delimiter: config.bar_delimiter(),
            ascii_max_range: config.ascii_max_range(),
            expected_bars,
        };
        let (sender, frames) = mpsc::channel();
        let finished = Arc::new(AtomicBool::new(false));
        let reader_finished = Arc::clone(&finished);
        let frame_delimiter = config.frame_delimiter();
        let worker = match spawn_worker("babydra-cava", move |stop| {
            run_reader(
                BufReader::new(stdout),
                sender,
                stop,
                frame_delimiter,
                options,
            );
            reader_finished.store(true, Ordering::SeqCst);
        }) {
            Ok(worker) => worker,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.into());
            }
        };
        Ok(Self {
            config,
            frames,
            child: Mutex::new(Some(child)),
            pid,
            finished,
            worker: Some(worker),
        })
    }

    pub fn spawn_default() -> Result<Self, CavaError> {
        Self::spawn(CavaConfig::default())
    }

    #[must_use]
    pub fn config(&self) -> &CavaConfig {
        &self.config
    }

    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        !self.finished.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn try_recv(&self) -> Option<SpectrumFrame> {
        self.frames.try_recv().ok()
    }

    #[must_use]
    pub fn latest(&self) -> Option<SpectrumFrame> {
        let mut latest = None;
        while let Ok(frame) = self.frames.try_recv() {
            latest = Some(frame);
        }
        latest
    }

    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        {
            let mut guard = self.child.lock().expect("cava child lock poisoned");
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        if let Some(worker) = self.worker.take() {
            worker.shutdown();
        }
        self.finished.store(true, Ordering::SeqCst);
    }
}

impl Drop for CavaService {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[derive(Debug, Clone)]
struct ReaderOptions {
    bar_delimiter: u8,
    ascii_max_range: u32,
    expected_bars: Option<usize>,
}

fn run_reader(
    mut reader: BufReader<std::process::ChildStdout>,
    sender: mpsc::Sender<SpectrumFrame>,
    stop: StopReceiver,
    frame_delimiter: u8,
    options: ReaderOptions,
) {
    loop {
        if stop.is_stopped() {
            break;
        }
        let mut chunk = Vec::new();
        match reader.read_until(frame_delimiter, &mut chunk) {
            Ok(0) => break,
            Ok(_) => {
                if chunk.last() == Some(&frame_delimiter) {
                    chunk.pop();
                }
                let text = String::from_utf8_lossy(&chunk);
                let Some(frame) = SpectrumFrame::parse_ascii(
                    &text,
                    options.bar_delimiter,
                    options.ascii_max_range,
                ) else {
                    continue;
                };
                if let Some(expected) = options.expected_bars {
                    if frame.len() != expected {
                        continue;
                    }
                }
                if sender.send(frame).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}
