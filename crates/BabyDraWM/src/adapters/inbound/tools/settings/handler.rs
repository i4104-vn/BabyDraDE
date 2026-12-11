use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Default)]
pub(crate) struct SettingsLauncher {
    finished: Option<Receiver<()>>,
}

impl SettingsLauncher {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn spawn(&mut self) {
        self.reap_finished();
        if self.finished.is_some() {
            return;
        }

        let exe = match std::env::current_exe() {
            Ok(exe) => exe,
            Err(error) => {
                tracing::warn!("cannot locate compositor binary for settings: {error}");
                return;
            }
        };

        match std::process::Command::new(exe).arg("--settings").spawn() {
            Ok(mut child) => {
                let (sender, receiver) = mpsc::channel();
                if let Err(error) =
                    common::threading::spawn_named("babydra-settings-wait", move || {
                        let _ = child.wait();
                        let _ = sender.send(());
                    })
                {
                    tracing::warn!("cannot wait for settings process: {error}");
                    return;
                }
                self.finished = Some(receiver);
            }
            Err(error) => {
                tracing::warn!("cannot start settings process: {error}");
            }
        }
    }

    fn reap_finished(&mut self) {
        let Some(receiver) = self.finished.take() else {
            return;
        };
        match receiver.try_recv() {
            Ok(()) | Err(TryRecvError::Disconnected) => {}
            Err(TryRecvError::Empty) => self.finished = Some(receiver),
        }
    }
}
