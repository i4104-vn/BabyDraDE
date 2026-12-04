use cairo::Context;
use chrono::{Datelike, NaiveDate};
use smithay::utils::{Logical, Point};
use ui_kit::drawing::{draw_text, paint_rounded, set_bold_font};

use super::state::{TopbarOverlay, CALENDAR_HEIGHT, CALENDAR_WIDTH, POPOVER_TOP};

impl TopbarOverlay {
    pub(super) fn handle_calendar_click(&mut self, position: Point<f64, Logical>) -> bool {
        let x = calendar_x(self.logical_width);
        if position.x < x || position.x > x + CALENDAR_WIDTH {
            return false;
        }
        if (POPOVER_TOP + 8.0..=POPOVER_TOP + 40.0).contains(&position.y) {
            if position.x <= x + 48.0 {
                self.calendar_month = shift_calendar_month(self.calendar_month, -1);
            } else if position.x >= x + CALENDAR_WIDTH - 48.0 {
                self.calendar_month = shift_calendar_month(self.calendar_month, 1);
            } else {
                return true;
            }
            return true;
        }

        let grid_top = POPOVER_TOP + 88.0;
        let col_width = (CALENDAR_WIDTH - 24.0) / 7.0;
        let row_height = 32.0;
        if position.y < grid_top || position.y > grid_top + row_height * 6.0 {
            return false;
        }
        let column = ((position.x - x - 12.0) / col_width).floor() as i32;
        let row = ((position.y - grid_top) / row_height).floor() as i32;
        if !(0..7).contains(&column) || !(0..6).contains(&row) {
            return false;
        }
        let first = self
            .calendar_month
            .with_day(1)
            .unwrap_or(self.calendar_month);
        let day = row * 7 + column - first.weekday().num_days_from_monday() as i32 + 1;
        let days_in_month = shift_calendar_month(first, 1)
            .signed_duration_since(first)
            .num_days() as i32;
        if (1..=days_in_month).contains(&day) {
            if let Some(date) = first.with_day(day as u32) {
                self.selected_date = date;
                return true;
            }
        }
        true
    }
}

pub(super) fn draw(
    context: &Context,
    width: f64,
    month: NaiveDate,
    selected_date: NaiveDate,
) -> Result<(), cairo::Error> {
    let x = calendar_x(width);
    paint_rounded(
        context,
        x,
        POPOVER_TOP,
        CALENDAR_WIDTH,
        CALENDAR_HEIGHT,
        18.0,
        (0.055, 0.06, 0.085, 0.98),
        Some((1.0, 1.0, 1.0, 0.14)),
    )?;

    paint_rounded(
        context,
        x + 10.0,
        POPOVER_TOP + 8.0,
        34.0,
        28.0,
        12.0,
        (0.13, 0.14, 0.18, 0.98),
        None,
    )?;
    paint_rounded(
        context,
        x + CALENDAR_WIDTH - 44.0,
        POPOVER_TOP + 8.0,
        34.0,
        28.0,
        12.0,
        (0.13, 0.14, 0.18, 0.98),
        None,
    )?;
    set_bold_font(context, 13.0);
    draw_text(
        context,
        "‹",
        x + 21.0,
        POPOVER_TOP + 28.0,
        (0.95, 0.96, 1.0, 1.0),
    )?;
    draw_text(
        context,
        "›",
        x + CALENDAR_WIDTH - 33.0,
        POPOVER_TOP + 28.0,
        (0.95, 0.96, 1.0, 1.0),
    )?;

    let month_title = month.format("%B %Y").to_string();
    set_bold_font(context, 12.0);
    let month_width = context.text_extents(&month_title)?.x_advance();
    draw_text(
        context,
        &month_title,
        x + (CALENDAR_WIDTH - month_width) / 2.0,
        POPOVER_TOP + 27.0,
        (1.0, 1.0, 1.0, 1.0),
    )?;

    let cell_width = (CALENDAR_WIDTH - 24.0) / 7.0;
    let weekday_y = POPOVER_TOP + 76.0;
    set_bold_font(context, 9.0);
    for (index, label) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        .iter()
        .enumerate()
    {
        let label_width = context.text_extents(label)?.x_advance();
        let label_x = x + 12.0 + index as f64 * cell_width + (cell_width - label_width) / 2.0;
        draw_text(context, label, label_x, weekday_y, (0.66, 0.69, 0.76, 1.0))?;
    }

    let first = month.with_day(1).unwrap_or(month);
    let first_weekday = first.weekday().num_days_from_monday() as i32;
    let days_in_month = shift_calendar_month(first, 1)
        .signed_duration_since(first)
        .num_days() as i32;
    let today = chrono::Local::now().date_naive();
    let grid_top = POPOVER_TOP + 88.0;
    let row_height = 32.0;
    for day in 1..=days_in_month {
        let index = first_weekday + day - 1;
        let column = index % 7;
        let row = index / 7;
        let cell_x = x + 12.0 + column as f64 * cell_width;
        let cell_y = grid_top + row as f64 * row_height;
        let is_selected = selected_date.year() == month.year()
            && selected_date.month() == month.month()
            && selected_date.day() == day as u32;
        let is_today = today == first.with_day(day as u32).unwrap_or(first);
        if is_selected || is_today {
            paint_rounded(
                context,
                cell_x + 2.0,
                cell_y + 2.0,
                cell_width - 4.0,
                row_height - 4.0,
                10.0,
                if is_selected {
                    (0.22, 0.48, 0.94, 0.92)
                } else {
                    (0.15, 0.17, 0.22, 0.98)
                },
                None,
            )?;
        }
        let label = day.to_string();
        set_bold_font(context, 10.0);
        let label_width = context.text_extents(&label)?.x_advance();
        draw_text(
            context,
            &label,
            cell_x + (cell_width - label_width) / 2.0,
            cell_y + 21.0,
            (0.94, 0.95, 0.98, 1.0),
        )?;
    }
    Ok(())
}

pub(super) fn calendar_x(width: f64) -> f64 {
    (width - CALENDAR_WIDTH - 12.0).max(8.0)
}

fn shift_calendar_month(month: NaiveDate, amount: i64) -> NaiveDate {
    let first = month.with_day(1).unwrap_or(month);
    let shifted = if amount < 0 {
        first.checked_sub_signed(chrono::Duration::days(1))
    } else {
        first.checked_add_signed(chrono::Duration::days(32))
    };
    shifted.and_then(|date| date.with_day(1)).unwrap_or(first)
}
