use cairo::Context;
use ui_kit::drawing::{draw_text, paint_rounded, set_bold_font};

use super::super::state::{BAR_HEIGHT, BAR_MARGIN_X, BAR_MARGIN_Y, PILL_RADIUS, TRAY_BUTTON_WIDTH};

pub(in crate::modules::shell::topbar::native) fn draw_topbar(
    context: &Context,
    width: f64,
    clock: &str,
    media: &str,
    ime_notice: Option<(&str, f64)>,
    network: &str,
    tray_count: usize,
    wifi_enabled: bool,
    volume: u8,
    muted: bool,
    battery: Option<u8>,
    vpn_active: bool,
    bluetooth_enabled: Option<bool>,
    brightness: Option<u8>,
    island_scale: f64,
) -> Result<(), cairo::Error> {
    let y = BAR_MARGIN_Y;
    let height = BAR_HEIGHT;
    let left_x = BAR_MARGIN_X;
    let left_w = 132.0;
    let center_w = 190.0;
    let center_x = (width - center_w) / 2.0;
    let right_w = 278.0;
    let right_x = right_pill_x(width);
    let surface = (0.055, 0.06, 0.085, 0.94);
    let border = (1.0, 1.0, 1.0, 0.12);

    for (x, pill_width) in [(left_x, left_w), (right_x, right_w)] {
        paint_rounded(
            context,
            x,
            y,
            pill_width,
            height,
            PILL_RADIUS,
            surface,
            Some(border),
        )?;
    }
    context.save()?;
    context.translate(center_x + center_w / 2.0, y + height / 2.0);
    context.scale(island_scale, island_scale);
    context.translate(-(center_x + center_w / 2.0), -(y + height / 2.0));
    paint_rounded(
        context,
        center_x,
        y,
        center_w,
        height,
        PILL_RADIUS,
        surface,
        Some(border),
    )?;
    context.restore()?;

    paint_rounded(
        context,
        left_x + 7.0,
        y + 5.0,
        26.0,
        26.0,
        13.0,
        (0.22, 0.48, 0.94, 0.96),
        None,
    )?;
    set_bold_font(context, 15.0);
    draw_text(context, "B", left_x + 16.2, y + 23.0, (1.0, 1.0, 1.0, 1.0))?;
    set_bold_font(context, 12.0);
    draw_text(
        context,
        "BabyDraDE",
        left_x + 42.0,
        y + 22.5,
        (0.96, 0.96, 0.99, 1.0),
    )?;

    let (island_title, island_alpha) = ime_notice.map_or_else(
        || (if media.is_empty() { "Welcome" } else { media }, 1.0),
        |(notice, alpha)| (notice, alpha),
    );
    set_bold_font(context, 11.0);
    let title = super::fit_label(context, island_title, center_w - 30.0)?;
    let title_w = context.text_extents(&title)?.x_advance();
    draw_text(
        context,
        &title,
        center_x + (center_w - title_w) / 2.0,
        y + 16.0,
        (0.98, 0.98, 1.0, island_alpha),
    )?;
    set_bold_font(context, 9.0);
    let clock_w = context.text_extents(clock)?.x_advance();
    draw_text(
        context,
        clock,
        center_x + (center_w - clock_w) / 2.0,
        y + 29.0,
        (0.72, 0.75, 0.82, 1.0),
    )?;

    let mut x = right_x + 12.0;
    if tray_count > 0 {
        paint_rounded(
            context,
            x,
            y + 6.0,
            TRAY_BUTTON_WIDTH - 6.0,
            24.0,
            12.0,
            (0.13, 0.14, 0.18, 0.98),
            None,
        )?;
        set_bold_font(context, 9.0);
        draw_text(
            context,
            &format!("Tray {tray_count}"),
            x + 6.0,
            y + 21.0,
            (0.88, 0.90, 0.94, 1.0),
        )?;
        x += TRAY_BUTTON_WIDTH;
    }

    let network_label = if wifi_enabled { network } else { "Wi-Fi off" };
    let mut right_labels = vec![super::fit_label(context, network_label, 44.0)?];
    if let Some(enabled) = bluetooth_enabled {
        right_labels.push(if enabled { "BT" } else { "BT off" }.to_string());
    }
    if vpn_active {
        right_labels.push("VPN".to_string());
    }
    right_labels.push(if muted {
        "Muted".to_string()
    } else {
        format!("{}%", volume)
    });
    if let Some(battery) = battery {
        right_labels.push(format!("{}%", battery));
    }
    if let Some(brightness) = brightness {
        right_labels.push(format!("☼{}", brightness));
    }

    let clock_x = right_x + right_w - 12.0 - 40.0;
    for label in right_labels {
        set_bold_font(context, 9.5);
        let label = super::fit_label(context, &label, 78.0)?;
        let label_width = context.text_extents(&label)?.x_advance();
        if x + label_width > clock_x - 6.0 {
            break;
        }
        draw_text(context, &label, x, y + 22.0, (0.88, 0.90, 0.94, 1.0))?;
        x += label_width + 7.0;
    }

    let time = chrono::Local::now().format("%H:%M").to_string();
    set_bold_font(context, 9.5);
    let time_width = context.text_extents(&time)?.x_advance();
    draw_text(
        context,
        &time,
        right_x + right_w - 12.0 - time_width,
        y + 22.0,
        (0.88, 0.90, 0.94, 1.0),
    )?;
    Ok(())
}

pub(in crate::modules::shell::topbar::native) fn right_pill_x(width: f64) -> f64 {
    (width - 278.0 - BAR_MARGIN_X).max(BAR_MARGIN_X + 132.0 + 12.0)
}
