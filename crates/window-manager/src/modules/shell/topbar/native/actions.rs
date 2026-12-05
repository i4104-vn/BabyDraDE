use std::process::Command;

use common::{PowerAction, BTN_LEFT, BTN_RIGHT};
use smithay::utils::{Logical, Point};

use super::drawing;
use super::state::{
    Popover, TopbarOverlay, BAR_HEIGHT, BAR_MARGIN_X, BAR_MARGIN_Y, POPOVER_TOP, POPOVER_WIDTH,
    ROW_HEIGHT, TRAY_BUTTON_WIDTH,
};

impl TopbarOverlay {
    /// Handles a topbar button press and reports whether the overlay consumed it.
    pub(crate) fn pointer_button(&mut self, position: Point<f64, Logical>, button: u32) -> bool {
        if !matches!(button, BTN_LEFT | BTN_RIGHT) {
            return false;
        }

        if self.popover != Popover::Closed {
            if button == BTN_RIGHT {
                self.set_popover(Popover::Closed);
                self.cache_key = None;
                return true;
            }
            if self.handle_popover_click(position) {
                self.cache_key = None;
                return true;
            }
            self.set_popover(Popover::Closed);
        }

        let x = position.x;
        let y = position.y;
        if y < BAR_MARGIN_Y || y > BAR_MARGIN_Y + BAR_HEIGHT {
            self.cache_key = None;
            return false;
        }

        if button == BTN_RIGHT {
            self.set_popover(Popover::QuickSettings);
        } else if (BAR_MARGIN_X..=BAR_MARGIN_X + 132.0).contains(&x) {
            self.set_popover(Popover::Power);
        } else {
            let center_width = 190.0;
            let center_x = (self.logical_width - center_width) / 2.0;
            let right_x = drawing::right_pill_x(self.logical_width);
            if (center_x..=center_x + center_width).contains(&x) {
                self.set_popover(Popover::Island);
            } else if (right_x..=right_x + 278.0).contains(&x) {
                let clock_start = right_x + 278.0 - 12.0 - 40.0;
                if x >= clock_start {
                    self.set_popover(Popover::Calendar);
                } else if !self.tray_items.is_empty()
                    && x <= right_x + 12.0 + TRAY_BUTTON_WIDTH - 6.0
                {
                    self.set_popover(Popover::Tray);
                } else {
                    self.set_popover(Popover::QuickSettings);
                }
            } else {
                return false;
            }
        }
        self.cache_key = None;
        true
    }

    fn handle_popover_click(&mut self, position: Point<f64, Logical>) -> bool {
        let width = self.logical_width;
        match self.popover {
            Popover::Calendar => return self.handle_calendar_click(position),
            Popover::Tray => return self.handle_tray_click(position),
            Popover::Clipboard => return self.handle_clipboard_click(position),
            _ => {}
        }
        let menu_x = match self.popover {
            Popover::QuickSettings | Popover::Settings => (width - POPOVER_WIDTH - 12.0).max(8.0),
            Popover::Island => ((width - POPOVER_WIDTH) / 2.0).max(8.0),
            Popover::Power => 8.0,
            Popover::Calendar | Popover::Tray | Popover::Clipboard => return false,
            Popover::Closed => return false,
        };
        let row = ((position.y - POPOVER_TOP - 38.0) / ROW_HEIGHT).floor() as isize;
        if position.x < menu_x || position.x > menu_x + POPOVER_WIDTH || row < 0 {
            return false;
        }

        match self.popover {
            Popover::QuickSettings => return self.handle_quick_settings_click(row),
            Popover::Settings => return self.handle_settings_click(row),
            Popover::Island => match row {
                0 => playerctl("play-pause"),
                1 => playerctl("previous"),
                2 => playerctl("next"),
                3 => return true,
                4 => {
                    self.set_popover(Popover::Clipboard);
                    return true;
                }
                5 => return true,
                _ => return false,
            },
            Popover::Power => match row {
                0 => execute_power(PowerAction::Shutdown),
                1 => execute_power(PowerAction::Reboot),
                2 => execute_power(PowerAction::Sleep),
                3 => execute_power(PowerAction::Logout),
                _ => return false,
            },
            Popover::Closed | Popover::Tray | Popover::Calendar | Popover::Clipboard => {
                return false;
            }
        }

        self.set_popover(Popover::Closed);
        true
    }

    fn handle_quick_settings_click(&mut self, row: isize) -> bool {
        match row {
            0 => services::system::set_volume(f64::from(self.volume.saturating_sub(5))),
            1 => services::system::set_volume(f64::from(self.volume.saturating_add(5).min(100))),
            2 => services::system::set_muted(!self.muted),
            3 => self.adjust_brightness(-10),
            4 => self.adjust_brightness(10),
            5 => self.toggle_wifi(),
            6 => self.toggle_bluetooth(),
            7 => self.toggle_vpn(),
            8 => return true,
            9 => {
                self.set_popover(Popover::Settings);
                return true;
            }
            10 => {
                self.set_popover(Popover::Tray);
                return true;
            }
            _ => return false,
        }
        self.refresh();
        self.set_popover(Popover::Closed);
        true
    }

    fn handle_settings_click(&mut self, row: isize) -> bool {
        match row {
            0 => self.toggle_wifi(),
            1 => self.toggle_bluetooth(),
            2 => self.toggle_vpn(),
            3 => self.adjust_brightness(-10),
            4 => self.adjust_brightness(10),
            5 => crate::modules::shell::settings::spawn(),
            6 => crate::modules::shell::lock::spawn(),
            7 => {
                self.set_popover(Popover::QuickSettings);
                return true;
            }
            _ => return false,
        }
        self.refresh();
        self.set_popover(Popover::Closed);
        true
    }

    fn handle_tray_click(&mut self, position: Point<f64, Logical>) -> bool {
        let x = drawing::right_panel_x(self.logical_width);
        let row = ((position.y - POPOVER_TOP - 38.0) / ROW_HEIGHT).floor() as usize;
        if position.x < x || position.x > x + POPOVER_WIDTH || row >= self.tray_items.len().min(8) {
            return false;
        }
        if let Some(item) = self.tray_items.get(row) {
            services::tray::activate_item(
                item,
                position.x.round() as i32,
                position.y.round() as i32,
                BTN_LEFT,
            );
        }
        self.set_popover(Popover::Closed);
        true
    }

    fn handle_clipboard_click(&mut self, position: Point<f64, Logical>) -> bool {
        let x = drawing::right_panel_x(self.logical_width);
        let row = ((position.y - POPOVER_TOP - 38.0) / ROW_HEIGHT).floor() as usize;
        if position.x < x || position.x > x + POPOVER_WIDTH {
            return false;
        }
        if self.clipboard_entries.is_empty() {
            self.set_popover(Popover::Closed);
            return true;
        }
        if row >= self.clipboard_entries.len().min(8) {
            return false;
        }
        if let Some(entry) = self.clipboard_entries.get(row) {
            super::clipboard::copy_to_system_clipboard(entry);
        }
        self.set_popover(Popover::Closed);
        true
    }

    fn toggle_wifi(&self) {
        if let Err(error) = services::system::wifi::set_wifi_enabled(!self.wifi_enabled) {
            tracing::warn!("failed to change Wi-Fi state: {error}");
        }
    }

    fn toggle_bluetooth(&self) {
        let Some(enabled) = self.bluetooth_enabled else {
            return;
        };
        let state = if enabled { "off" } else { "on" };
        match Command::new("bluetoothctl").args(["power", state]).output() {
            Ok(output) if output.status.success() => {}
            Ok(output) => tracing::warn!(
                "failed to change Bluetooth state: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
            Err(error) => tracing::warn!("failed to change Bluetooth state: {error}"),
        }
    }

    fn toggle_vpn(&self) {
        let connection = if self.vpn_active {
            self.vpn_connections
                .iter()
                .find(|connection| connection.active)
        } else {
            self.vpn_connections.first()
        };
        if let Some(connection) = connection {
            if let Err(error) =
                services::system::vpn::set_vpn_active(&connection.uuid, !connection.active)
            {
                tracing::warn!("failed to change VPN state: {error}");
            }
        }
    }

    fn adjust_brightness(&self, amount: i16) {
        let Some(current) = self.brightness else {
            return;
        };
        let target = (i16::from(current) + amount).clamp(1, 100) as u8;
        if let Err(error) =
            services::system::hardware::BacklightReader::new().set_brightness_percent(target)
        {
            tracing::warn!("failed to set display brightness: {error}");
        }
    }
}

pub(super) fn bluetooth_enabled() -> Option<bool> {
    let output = Command::new("bluetoothctl").arg("show").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name.trim() == "Powered").then(|| value.trim().eq_ignore_ascii_case("yes"))
        })
}

pub(super) fn read_media_title() -> Option<String> {
    let output = Command::new("playerctl")
        .args(["metadata", "--format", "{{ title }}"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let title = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!title.is_empty()).then_some(title)
}

fn playerctl(command: &str) {
    let _ = Command::new("playerctl").arg(command).spawn();
}

fn execute_power(action: PowerAction) {
    if let Err(error) = action.execute() {
        tracing::warn!("failed to execute power action {action:?}: {error}");
    }
}
