//! Widget construction and pure layout rules for the panel tray.
//!
//! The panel capsule holds at most [`TRAY_ICONS_PER_ROW`] icons followed by the
//! temperature widget. Extra icons live in a popover anchored to the capsule:
//! a separate surface, so revealing them never changes the panel's height or
//! moves any other panel widget. With three or fewer icons the popover stays
//! hidden and the capsule keeps its compact size.

use gtk4::prelude::*;
use services::tray::TrayItem;
use std::time::{Duration, Instant};
use ui_kit::icons::get_theme_or_svg_icon;

const TRAY_ICON_SIZE: i32 = 16;

/// Icons per row in the expanded grid (the temperature occupies a fourth column).
pub(crate) const TRAY_ICONS_PER_ROW: usize = 3;

/// SNI icons shown in the compact row. Together with the always-present
/// temperature widget that makes exactly three visible icons by default.
pub(crate) const COMPACT_ICON_COUNT: usize = TRAY_ICONS_PER_ROW - 1;

/// Grace period after the pointer (or the last context menu) leaves both the
/// panel capsule and its popover before the rows fold back up.
pub(crate) const AUTO_CLOSE_GRACE: Duration = Duration::from_millis(300);

/// Interaction state used to decide whether the extra rows stay visible.
///
/// The state is deliberately display-independent so the visibility rule can be
/// unit tested without a running GTK main loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TrayVisibility {
    /// Pointer is on the compact row inside the panel.
    pub pointer_in_tray: bool,
    /// Pointer is on the popover holding the extra rows.
    pub pointer_in_extension: bool,
    /// A shared context menu is currently open somewhere in the shell.
    pub menu_open: bool,
    /// Moment the pointer left both surfaces, if it has left at all.
    pub left_at: Option<Instant>,
}

/// Whether the extra rows should stay open for `visibility` at `now`.
///
/// Hovering either surface or an open context menu keeps them open. Once both
/// are left and no menu is open, they survive for [`AUTO_CLOSE_GRACE`] so that
/// crossing the gap between the panel and the popover does not cause a flicker.
pub(crate) fn should_show_expanded(visibility: &TrayVisibility, now: Instant) -> bool {
    if visibility.pointer_in_tray || visibility.pointer_in_extension || visibility.menu_open {
        return true;
    }

    visibility
        .left_at
        .is_some_and(|left| now.saturating_duration_since(left) < AUTO_CLOSE_GRACE)
}

/// Expansion is only needed when the icons no longer fit in the compact row.
/// With two or fewer SNI icons (three visible including temperature) the
/// capsule stays fixed, even while hovered.
pub(crate) fn should_expand(item_count: usize, visibility: &TrayVisibility, now: Instant) -> bool {
    item_count > COMPACT_ICON_COUNT && should_show_expanded(visibility, now)
}

/// Splits tray items into rows of at most [`TRAY_ICONS_PER_ROW`] icons.
pub(crate) fn chunk_tray_items<T>(items: &[T]) -> Vec<&[T]> {
    items.chunks(TRAY_ICONS_PER_ROW).collect()
}

/// Icons displayed in the compact row. The caller appends the temperature
/// widget separately so it stays pinned to the right.
pub(crate) fn compact_tray_items<T>(items: &[T]) -> &[T] {
    &items[..items.len().min(COMPACT_ICON_COUNT)]
}

/// The always-visible capsule in the panel. Only this box keeps the
/// `panel-tray-box` class: the popover is a separate, borderless surface.
pub fn build_tray_container() -> gtk4::Box {
    let tray_container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    tray_container.add_css_class("panel-tray-box");
    tray_container.set_valign(gtk4::Align::Center);
    tray_container.set_halign(gtk4::Align::Center);
    tray_container.set_visible(false);
    tray_container
}

/// Compact row box holding the compact icons and the temperature widget.
/// Adapts dynamically to the number of icons present without fixed blank spacing.
pub(crate) fn build_compact_box() -> gtk4::Box {
    let b = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    b.set_valign(gtk4::Align::Center);
    b.set_halign(gtk4::Align::Center);
    b
}

/// Grid for the popover holding all icons in rows of 3, plus temperature at top-right.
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

pub fn build_tray_button(item: &TrayItem) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("panel-tray-item-btn");

    // Hover always shows a name, even for items that only advertise an id.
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

        // Never having entered the tray must not keep it open either.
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

        // Even with many icons, leaving the tray folds it back up.
        assert!(!should_expand(7, &TrayVisibility::default(), now));
    }
}
