use gtk4::prelude::*;

use services::tray::TrayItem;

use ui_kit::icons::get_theme_or_svg_icon;

const TRAY_ICON_SIZE: i32 = 16;

pub(crate) const COMPACT_ICON_COUNT: usize = 2;

#[cfg(test)]
pub(crate) const COMPACT_CELL_COUNT: usize = COMPACT_ICON_COUNT + 1;

pub(crate) const TRAY_CELL_SPACING: i32 = 4;

pub(crate) const TRAY_BOX_H_PADDING: i32 = 12;

pub(crate) const FALLBACK_CELL_WIDTH: i32 = 24;

#[cfg(test)]
pub(crate) fn compact_tray_items<T>(items: &[T]) -> &[T] {
    &items[..items.len().min(COMPACT_ICON_COUNT)]
}

pub(crate) fn row_width(cell_widths: &[i32], spacing: i32) -> i32 {
    match cell_widths.len() {
        0 => 0,
        count => cell_widths.iter().sum::<i32>() + (count as i32 - 1) * spacing,
    }
}

pub(crate) fn compact_row_width(item_count: usize, icon_width: i32, temperature_width: i32) -> i32 {
    let mut cells = vec![icon_width; item_count.min(COMPACT_ICON_COUNT)];
    cells.push(temperature_width);
    row_width(&cells, TRAY_CELL_SPACING) + TRAY_BOX_H_PADDING
}

pub(crate) fn full_row_width(item_count: usize, icon_width: i32, temperature_width: i32) -> i32 {
    let mut cells = vec![icon_width; item_count];
    cells.push(temperature_width);
    row_width(&cells, TRAY_CELL_SPACING) + TRAY_BOX_H_PADDING
}

pub fn build_tray_container() -> gtk4::Box {
    let tray_container = gtk4::Box::new(gtk4::Orientation::Horizontal, TRAY_CELL_SPACING);
    tray_container.add_css_class("panel-tray-box");
    tray_container.set_valign(gtk4::Align::Center);
    tray_container.set_halign(gtk4::Align::End);
    tray_container.set_visible(true);
    tray_container
}

pub fn build_tray_button(item: &TrayItem) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("panel-tray-item-btn");
    btn.set_valign(gtk4::Align::Center);
    btn.set_halign(gtk4::Align::Center);
    btn.set_receives_default(false);
    btn.set_focusable(false);
    update_tray_button(&btn, item, true);
    btn
}

pub(crate) fn update_tray_button(btn: &gtk4::Button, item: &TrayItem, icon_changed: bool) {
    let tooltip = if item.title.trim().is_empty() {
        if item.icon_name.is_empty() {
            &item.service
        } else {
            &item.icon_name
        }
    } else {
        &item.title
    };
    btn.set_tooltip_text(Some(tooltip));
    if icon_changed {
        btn.set_child(Some(&get_theme_or_svg_icon(
            &item.icon_name,
            TRAY_ICON_SIZE,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_row_is_at_most_three_cells() {
        assert_eq!(COMPACT_CELL_COUNT, 3);
        assert_eq!(COMPACT_CELL_COUNT, COMPACT_ICON_COUNT + 1);
        let items: Vec<usize> = (0..7).collect();
        assert!(compact_tray_items::<usize>(&[]).is_empty());
        assert_eq!(compact_tray_items(&items[..1]), &[0]);
        assert_eq!(compact_tray_items(&items[..2]), &[0, 1]);
        assert_eq!(compact_tray_items(&items), &[0, 1]);
        assert!(compact_tray_items(&items).len() <= COMPACT_ICON_COUNT);
    }
    #[test]
    fn row_width_counts_only_the_gaps_between_cells() {
        assert_eq!(row_width(&[], TRAY_CELL_SPACING), 0);
        assert_eq!(row_width(&[20], TRAY_CELL_SPACING), 20);
        assert_eq!(row_width(&[20, 30], TRAY_CELL_SPACING), 54);
        assert_eq!(row_width(&[20, 20, 30], TRAY_CELL_SPACING), 78);
    }
    #[test]
    fn compact_width_is_two_icons_plus_temperature() {
        assert_eq!(compact_row_width(5, 20, 30), 90);
        assert_eq!(compact_row_width(2, 20, 30), 90);
        assert_eq!(compact_row_width(1, 20, 30), 66);
        assert_eq!(compact_row_width(0, 20, 30), 42);
        assert!(compact_row_width(0, 0, 0) >= TRAY_BOX_H_PADDING);
    }
    #[test]
    fn full_width_scales_with_every_icon_in_one_row() {
        assert_eq!(full_row_width(0, 20, 30), 42);
        assert_eq!(full_row_width(1, 20, 30), 66);
        assert_eq!(full_row_width(2, 20, 30), 90);
        assert_eq!(full_row_width(7, 20, 30), 210);
        assert_eq!(
            full_row_width(7, 20, 30) - full_row_width(2, 20, 30),
            5 * 24
        );
    }
    #[test]
    fn full_width_is_never_smaller_than_compact_width() {
        for count in 0..=12 {
            assert!(full_row_width(count, 20, 30) >= compact_row_width(count, 20, 30));
        }
    }
}
