use crate::application::ports::AudioCommandPort;
use common::enums::MuteState;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct SetVolumeCommand {
    pub volume: f64,
}

#[derive(Clone, Copy)]
pub struct SetMutedCommand {
    pub mute: MuteState,
}

pub struct AudioCommandHandler {
    port: Arc<dyn AudioCommandPort>,
}

impl AudioCommandHandler {
    pub fn new(port: Arc<dyn AudioCommandPort>) -> Self {
        Self { port }
    }

    pub fn set_volume(&self, command: SetVolumeCommand) {
        self.port.set_volume(command.volume.clamp(0.0, 150.0));
    }

    pub fn set_muted(&self, command: SetMutedCommand) {
        self.port.set_muted(command.mute);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryTopbarAdapter;
    use crate::application::ports::AudioReadPort;

    #[test]
    fn clamps_volume_and_updates_mute() {
        let adapter = Arc::new(InMemoryTopbarAdapter::default());
        let handler = AudioCommandHandler::new(adapter.clone());

        handler.set_volume(SetVolumeCommand { volume: 220.0 });
        handler.set_muted(SetMutedCommand {
            mute: MuteState::Muted,
        });

        let state = adapter.volume_state();
        assert_eq!(state.volume(), 150.0);
        assert!(state.muted());
    }
}
