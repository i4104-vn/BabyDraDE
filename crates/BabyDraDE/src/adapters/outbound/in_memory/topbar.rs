use crate::application::ports::{
    AudioCommandPort, AudioReadPort, BrightnessCommandPort, BrightnessReadPort, NetworkReadPort,
    NightLightCommandPort, NightLightReadPort, WindowCommandPort, WindowReadPort,
};
use crate::domain::island::{BatteryReading, NetworkSnapshot, NetworkStatus, VolumeState};
use crate::domain::topbar::{HostDetails, ProcessUsage, SystemMetrics, Temperature};
use common::protocol::ActiveWindowInfo;
use std::sync::{Mutex, MutexGuard};

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Default)]
pub struct InMemoryTopbarAdapter {
    pub active_window: Mutex<Option<ActiveWindowInfo>>,
    pub windows: Mutex<Vec<ActiveWindowInfo>>,
    pub host_details: Mutex<HostDetails>,
    pub volume: Mutex<VolumeState>,
    pub brightness: Mutex<f64>,
    pub night_light: Mutex<bool>,
    pub bluetooth_enabled: Mutex<bool>,
    pub vpn_active: Mutex<bool>,
    pub active_network: Mutex<NetworkStatus>,
    pub network_snapshot: Mutex<NetworkSnapshot>,
    pub battery: Mutex<Option<BatteryReading>>,
    pub ac_online: Mutex<bool>,
    pub clipboard_revision: Mutex<u64>,
    pub clipboard_enabled: Mutex<bool>,
    pub metrics: Mutex<SystemMetrics>,
    pub cpu_temp: Mutex<Option<f32>>,
    pub temperatures: Mutex<Vec<Temperature>>,
    pub last_ime_language: Mutex<Option<String>>,
}

impl WindowReadPort for InMemoryTopbarAdapter {
    fn active_window(&self) -> Option<ActiveWindowInfo> {
        lock(&self.active_window).clone()
    }

    fn windows(&self) -> Vec<ActiveWindowInfo> {
        lock(&self.windows).clone()
    }

    fn app_display_name(&self, window: &ActiveWindowInfo) -> String {
        window.app_id.clone()
    }

    fn process_usage(&self, _pid: u32) -> Option<ProcessUsage> {
        None
    }
}

impl WindowCommandPort for InMemoryTopbarAdapter {
    fn close_window(&self, _app_id: &str, _title: &str) {}
    fn activate_window(&self, _app_id: &str, _title: &str) {}
    fn close_all_windows(&self, _app_id: &str) {}
    fn new_window(&self, _app_id: &str, _title: &str, _process_id: Option<u32>) {}
    fn cycle_windows(&self, _backwards: bool) {}
    fn commit_window_cycle(&self) {}
}

impl AudioReadPort for InMemoryTopbarAdapter {
    fn volume_state(&self) -> VolumeState {
        *self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn volume_output_name(&self) -> Option<String> {
        None
    }
}

impl AudioCommandPort for InMemoryTopbarAdapter {
    fn set_volume(&self, volume: f64) {
        let mut state = self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mute_state = if state.muted() {
            common::enums::MuteState::Muted
        } else {
            common::enums::MuteState::Unmuted
        };
        *state = VolumeState::new(volume, mute_state);
    }

    fn set_muted(&self, muted: bool) {
        let mut state = self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mute_state = if muted {
            common::enums::MuteState::Muted
        } else {
            common::enums::MuteState::Unmuted
        };
        *state = VolumeState::new(state.volume(), mute_state);
    }
}

impl BrightnessReadPort for InMemoryTopbarAdapter {
    fn brightness(&self) -> f64 {
        *self
            .brightness
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl BrightnessCommandPort for InMemoryTopbarAdapter {
    fn set_brightness(&self, brightness: f64) {
        *self
            .brightness
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = brightness;
    }
}

impl NightLightReadPort for InMemoryTopbarAdapter {
    fn night_light_active(&self) -> bool {
        *self
            .night_light
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl NightLightCommandPort for InMemoryTopbarAdapter {
    fn set_night_light_active(&self, enabled: bool) {
        *self
            .night_light
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = enabled;
    }
}

impl NetworkReadPort for InMemoryTopbarAdapter {
    fn vpn_active(&self) -> bool {
        *self
            .vpn_active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn active_network(&self) -> NetworkStatus {
        lock(&self.active_network).clone()
    }

    fn network_snapshot(&self) -> NetworkSnapshot {
        lock(&self.network_snapshot).clone()
    }

    fn network_speed(&self) -> (f32, f32) {
        (0.0, 0.0)
    }
}
