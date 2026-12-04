use cairo::Context;
use ui_kit::drawing::{draw_text, paint_rounded, set_bold_font};

use super::super::state::{POPOVER_TOP, POPOVER_WIDTH, ROW_HEIGHT};

pub(in crate::modules::shell::topbar::native) fn draw_quick_settings(
    context: &Context,
    width: f64,
    wifi_enabled: bool,
    volume: u8,
    muted: bool,
    network: &str,
    vpn_active: bool,
    bluetooth_enabled: Option<bool>,
    brightness: Option<u8>,
    tray_count: usize,
) -> Result<(), cairo::Error> {
    let x = (width - POPOVER_WIDTH - 12.0).max(8.0);
    let bluetooth = bluetooth_enabled.map_or("Unavailable", |enabled| {
        if enabled {
            "Turn Bluetooth off"
        } else {
            "Turn Bluetooth on"
        }
    });
    let brightness = brightness.map_or_else(
        || "Brightness unavailable".to_string(),
        |level| format!("Brightness down · {level}%"),
    );
    draw_panel(
        context,
        x,
        "Quick settings",
        &[
            &format!("Volume down · {}%", volume),
            &format!("Volume up · {}%", volume),
            if muted { "Unmute" } else { "Mute" },
            &brightness,
            "Brightness up",
            if wifi_enabled {
                "Turn Wi-Fi off"
            } else {
                "Turn Wi-Fi on"
            },
            bluetooth,
            if vpn_active {
                "Disconnect VPN"
            } else {
                "Connect VPN"
            },
            network,
            "More settings",
            &format!("Status tray · {tray_count}"),
        ],
    )
}

pub(in crate::modules::shell::topbar::native) fn draw_settings(
    context: &Context,
    width: f64,
    wifi_enabled: bool,
    vpn_active: bool,
    bluetooth_enabled: Option<bool>,
    brightness: Option<u8>,
) -> Result<(), cairo::Error> {
    let x = (width - POPOVER_WIDTH - 12.0).max(8.0);
    draw_panel(
        context,
        x,
        "System settings",
        &[
            if wifi_enabled {
                "Wi-Fi: on · toggle"
            } else {
                "Wi-Fi: off · toggle"
            },
            match bluetooth_enabled {
                Some(true) => "Bluetooth: on · toggle",
                Some(false) => "Bluetooth: off · toggle",
                None => "Bluetooth unavailable",
            },
            if vpn_active {
                "VPN: connected · toggle"
            } else {
                "VPN: off · toggle"
            },
            &brightness.map_or_else(
                || "Brightness unavailable".to_string(),
                |level| format!("Brightness down · {level}%"),
            ),
            "Brightness up",
            "Open Settings",
            "Lock Screen",
            "Back to Quick Settings",
        ],
    )
}

pub(in crate::modules::shell::topbar::native) fn draw_tray(
    context: &Context,
    width: f64,
    items: &[services::tray::TrayItem],
) -> Result<(), cairo::Error> {
    let x = right_panel_x(width);
    let labels: Vec<String> = if items.is_empty() {
        vec!["No status items".to_string()]
    } else {
        items
            .iter()
            .take(8)
            .map(|item| {
                if item.title.is_empty() {
                    item.icon_name.clone()
                } else {
                    item.title.clone()
                }
            })
            .collect()
    };
    let rows: Vec<&str> = labels.iter().map(String::as_str).collect();
    draw_panel(context, x, "Status tray", &rows)
}

pub(in crate::modules::shell::topbar::native) fn draw_clipboard(
    context: &Context,
    width: f64,
    entries: &[services::system::clipboard::ClipboardEntry],
) -> Result<(), cairo::Error> {
    let labels: Vec<String> = if entries.is_empty() {
        vec!["Clipboard history is empty".to_string()]
    } else {
        entries
            .iter()
            .take(8)
            .enumerate()
            .map(|(index, entry)| {
                let preview = if entry.mime.starts_with("image/") {
                    format!("Image · {}", entry.mime)
                } else {
                    entry
                        .preview
                        .lines()
                        .next()
                        .map(str::trim)
                        .filter(|line| !line.is_empty())
                        .unwrap_or("Empty item")
                        .chars()
                        .take(80)
                        .collect::<String>()
                };
                format!("{}. {preview}", index + 1)
            })
            .collect()
    };
    let rows: Vec<&str> = labels.iter().map(String::as_str).collect();
    let title = format!("Clipboard history · {}", entries.len());
    draw_panel(context, right_panel_x(width), &title, &rows)
}

pub(in crate::modules::shell::topbar::native) fn draw_island(
    context: &Context,
    width: f64,
    clock: &str,
    media: &str,
    clipboard_count: usize,
) -> Result<(), cairo::Error> {
    let x = ((width - POPOVER_WIDTH) / 2.0).max(8.0);
    let title = if media.is_empty() {
        "Dynamic Island"
    } else {
        media
    };
    draw_panel(
        context,
        x,
        title,
        &[
            "Play / Pause",
            "Previous Track",
            "Next Track",
            clock,
            &format!("Clipboard history · {clipboard_count}"),
            "Screen recording unavailable",
        ],
    )
}

pub(in crate::modules::shell::topbar::native) fn draw_power(
    context: &Context,
) -> Result<(), cairo::Error> {
    draw_panel(
        context,
        8.0,
        "Session",
        &["Shut Down", "Restart", "Suspend", "Log Out"],
    )
}

pub(super) fn draw_panel(
    context: &Context,
    x: f64,
    title: &str,
    rows: &[&str],
) -> Result<(), cairo::Error> {
    let height = 38.0 + ROW_HEIGHT * rows.len() as f64 + 8.0;
    paint_rounded(
        context,
        x,
        POPOVER_TOP,
        POPOVER_WIDTH,
        height,
        18.0,
        (0.055, 0.06, 0.085, 0.98),
        Some((1.0, 1.0, 1.0, 0.14)),
    )?;
    set_bold_font(context, 12.0);
    draw_text(
        context,
        title,
        x + 16.0,
        POPOVER_TOP + 24.0,
        (1.0, 1.0, 1.0, 1.0),
    )?;
    for (index, row) in rows.iter().enumerate() {
        let row_y = POPOVER_TOP + 38.0 + index as f64 * ROW_HEIGHT;
        paint_rounded(
            context,
            x + 8.0,
            row_y,
            POPOVER_WIDTH - 16.0,
            ROW_HEIGHT - 2.0,
            10.0,
            (0.13, 0.14, 0.18, 0.98),
            None,
        )?;
        set_bold_font(context, 10.0);
        let label = super::fit_label(context, row, POPOVER_WIDTH - 36.0)?;
        draw_text(
            context,
            &label,
            x + 18.0,
            row_y + 22.0,
            (0.93, 0.94, 0.97, 1.0),
        )?;
    }
    Ok(())
}

pub(in crate::modules::shell::topbar::native) fn right_panel_x(width: f64) -> f64 {
    (width - POPOVER_WIDTH - 12.0).max(8.0)
}
