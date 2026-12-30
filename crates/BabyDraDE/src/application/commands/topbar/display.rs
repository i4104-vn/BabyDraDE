use crate::application::ports::BrightnessCommandPort;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct SetBrightnessCommand {
    pub brightness: f64,
}

pub struct DisplayCommandHandler {
    brightness: Arc<dyn BrightnessCommandPort>,
}

impl DisplayCommandHandler {
    pub fn new(brightness: Arc<dyn BrightnessCommandPort>) -> Self {
        Self { brightness }
    }

    pub fn set_brightness(&self, command: SetBrightnessCommand) {
        self.brightness
            .set_brightness(command.brightness.clamp(1.0, 100.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryTopbarAdapter;
    use crate::application::ports::BrightnessReadPort;

    #[test]
    fn clamps_brightness_within_valid_range() {
        let adapter = Arc::new(InMemoryTopbarAdapter::default());
        let handler = DisplayCommandHandler::new(adapter.clone());

        handler.set_brightness(SetBrightnessCommand { brightness: 0.0 });
        assert_eq!(adapter.brightness(), 1.0);

        handler.set_brightness(SetBrightnessCommand { brightness: 150.0 });
        assert_eq!(adapter.brightness(), 100.0);
    }
}
