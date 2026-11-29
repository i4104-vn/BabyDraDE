use gtk4::prelude::*;
use services::tray::TrayItem;
use std::time::{Duration, Instant};
use ui_kit::icons::get_theme_or_svg_icon;

const TRAY_ICON_SIZE: i32 = 16;

pub(crate) const TRAY_ICONS_PER_ROW: usize = 3;

pub(crate) const COMPACT_ICON_COUNT: usize = TRAY_ICONS_PER_ROW - 1;

pub(crate) const AUTO_CLOSE_GRACE: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TrayVisibility {
    pub pointer_in_tray: bool,
    pub pointer_in_extension: bool,
    pub menu_open: bool,
    pub left_at: Option<Instant>,
}

pub(crate) fn should_show_expanded(visibility: &TrayVisibility, now: Instant) -> bool {
    if visibility.pointer_in_tray || visibility.pointer_in_extension || visibility.menu_open {
        return true;
    }

    visibility
        .left_at
        .is_some_and(|left| now.saturating_duration_since(left) < AUTO_CLOSE_GRACE)
}

pub(crate) fn should_expand(item_count: usize, visibility: &TrayVisibility, now: Instant) -> bool {
    item_count > COMPACT_ICON_COUNT && should_show_expanded(visibility, now)
}

pub(crate) fn chunk_tray_items<T>(items: &[T]) -> Vec<&[T]> {
    items.chunks(TRAY_ICONS_PER_ROW).collect()
}

pub(crate) fn compact_tray_items<T>(items: &[T]) -> &[T] {
    &items[..items.len().min(COMPACT_ICON_COUNT)]
}

pub fn build_tray_container() -> gtk4::Box {
    let tray_container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    tray_container.add_css_class("panel-tray-box");
    tray_container.set_valign(gtk4::Align::Center);
    tray_container.set_halign(gtk4::Align::Center);
    tray_container.set_visible(false);
    tray_container
}

pub(crate) fn build_compact_box() -> gtk4::Box {
    let b = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    b.set_valign(gtk4::Align::Center);
    b.set_halign(gtk4::Align::Center);
    b
}

pub(crate) fn build_expanded_grid() -> gtk4::Grid {
    let grid = gtk4::Grid::new();
    grid.set_column_spacing(4);
    grid.set_row_spacing(4);
    grid.set_column_homogeneous(true);
    grid.set_row_homogeneous(true);
    grid.set_halign(gtk4::Align::Center);
    grid.set_valign(gtk4::Align::Center);
    grid
}

/// Builds a non-focusable icon button with a tooltip for a tray item.
pub fn build_tray_button(item: &TrayItem) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("panel-tray-item-btn");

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

    btn.set_valign(gtk4::Align::Center);
    btn.set_halign(gtk4::Align::Center);
    btn.set_receives_default(false);
    btn.set_focusable(false);
    btn.set_child(Some(&get_theme_or_svg_icon(
        &item.icon_name,
        TRAY_ICON_SIZE,
    )));

    btn
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(count: usize) -> Vec<usize> {
        (0..count).collect()
    }

    #[test]
    fn chunking_uses_rows_of_three_and_keeps_a_short_last_row() {
        assert!(chunk_tray_items::<usize>(&[]).is_empty());
        assert_eq!(chunk_tray_items(&items(1)), vec![&[0][..]]);
        assert_eq!(chunk_tray_items(&items(3)), vec![&[0, 1, 2][..]]);
        assert_eq!(
            chunk_tray_items(&items(7)),
            vec![&[0, 1, 2][..], &[3, 4, 5][..], &[6][..]]
        );
    }

    #[test]
    fn compact_row_shows_two_icons_before_temperature() {
        assert!(compact_tray_items::<usize>(&[]).is_empty());
        assert_eq!(compact_tray_items(&items(1)), &[0]);
        assert_eq!(compact_tray_items(&items(2)), &[0, 1]);
        assert_eq!(compact_tray_items(&items(3)), &[0, 1]);
        assert_eq!(compact_tray_items(&items(7)), &[0, 1]);
        assert_eq!(COMPACT_ICON_COUNT + 1, TRAY_ICONS_PER_ROW);
    }

    #[test]
    fn hover_or_open_menu_keeps_the_tray_expanded() {
        let now = Instant::now();
        let state = TrayVisibility {
            pointer_in_tray: true,
            ..Default::default()
        };
        assert!(should_show_expanded(&state, now));

        let state = TrayVisibility {
            pointer_in_extension: true,
            ..Default::default()
        };
        assert!(should_show_expanded(&state, now));

        let state = TrayVisibility {
            menu_open: true,
            left_at: Some(now - AUTO_CLOSE_GRACE * 2),
            ..Default::default()
        };
        assert!(should_show_expanded(&state, now));
    }

    #[test]
    fn leaving_the_tray_closes_only_after_the_grace_period() {
        let now = Instant::now();
        let state = TrayVisibility {
            left_at: Some(now - Duration::from_millis(50)),
            ..Default::default()
        };
        assert!(should_show_expanded(&state, now));

        let state = TrayVisibility {
            left_at: Some(now - AUTO_CLOSE_GRACE),
            ..Default::default()
        };
        assert!(!should_show_expanded(&state, now));

        assert!(!should_show_expanded(&TrayVisibility::default(), now));
    }

    #[test]
    fn only_more_than_two_icons_can_expand_the_tray() {
        let now = Instant::now();
        let hovered = TrayVisibility {
            pointer_in_tray: true,
            ..Default::default()
        };

        for count in 0..=COMPACT_ICON_COUNT {
            assert!(!should_expand(count, &hovered, now));
        }

        for count in COMPACT_ICON_COUNT + 1..=9 {
            assert!(should_expand(count, &hovered, now));
        }

        assert!(!should_expand(7, &TrayVisibility::default(), now));
    }
}
