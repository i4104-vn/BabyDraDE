//! Widget construction and pure layout rules for the panel tray.
//!
//! The tray is one capsule that grows downward in place: its first row holds
//! at most [`TRAY_ICONS_PER_ROW`] icons plus the temperature widget, and any
//! remaining icons are revealed in rows of three below it. When three or fewer
//! icons are registered the capsule keeps its compact height. There is no
//! popover and no second bordered box inside the capsule.

use gtk4::prelude::*;
use services::tray::TrayItem;
use std::time::{Duration, Instant};
use ui_kit::icons::get_theme_or_svg_icon;

const TRAY_ICON_SIZE: i32 = 16;

/// Icons per row in both the compact row and the revealed rows.
pub(crate) const TRAY_ICONS_PER_ROW: usize = 3;

/// Grace period after the pointer (or the last context menu) leaves the tray
/// before the extra rows are folded back up.
pub(crate) const AUTO_CLOSE_GRACE: Duration = Duration::from_millis(300);

/// Interaction state used to decide whether the extra rows stay visible.
///
/// The state is deliberately display-independent so the visibility rule can be
/// unit tested without a running GTK main loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TrayVisibility {
    /// Pointer is anywhere on the tray capsule, including revealed rows.
    pub pointer_in_tray: bool,
    /// A shared context menu is currently open somewhere in the shell.
    pub menu_open: bool,
    /// Moment the pointer left the tray, if it has left at all.
    pub left_at: Option<Instant>,
}

/// Whether the tray should stay open for `visibility` at `now`.
///
/// Hovering the capsule or an open context menu keeps it open. Once both are
/// gone it survives for [`AUTO_CLOSE_GRACE`] so a menu can take focus without
/// folding the rows away mid-transition.
pub(crate) fn should_show_expanded(visibility: &TrayVisibility, now: Instant) -> bool {
    if visibility.pointer_in_tray || visibility.menu_open {
        return true;
    }

    visibility
        .left_at
        .is_some_and(|left| now.saturating_duration_since(left) < AUTO_CLOSE_GRACE)
}

/// Expansion only makes sense when there are more icons than fit in one row.
/// With three or fewer icons the capsule stays fixed, even while hovered.
pub(crate) fn should_expand(item_count: usize, visibility: &TrayVisibility, now: Instant) -> bool {
    item_count > TRAY_ICONS_PER_ROW && should_show_expanded(visibility, now)
}

/// Splits tray items into rows of at most [`TRAY_ICONS_PER_ROW`] icons.
pub(crate) fn chunk_tray_items<T>(items: &[T]) -> Vec<&[T]> {
    items.chunks(TRAY_ICONS_PER_ROW).collect()
}

/// Icons displayed in the always-visible first row. The caller appends the
/// temperature widget separately so it stays pinned to the top-right.
pub(crate) fn collapsed_tray_items<T>(items: &[T]) -> &[T] {
    &items[..items.len().min(TRAY_ICONS_PER_ROW)]
}

/// Icons that need the extra rows below the first one.
pub(crate) fn overflow_tray_items<T>(items: &[T]) -> &[T] {
    &items[items.len().min(TRAY_ICONS_PER_ROW)..]
}

/// The tray capsule itself. The revealed rows are direct descendants (through
/// a `Revealer`), so the whole widget grows downward as one bordered surface.
pub fn build_tray_container() -> gtk4::Box {
    let tray_container = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    tray_container.add_css_class("panel-tray-box");
    tray_container.set_valign(gtk4::Align::Center);
    tray_container.set_halign(gtk4::Align::Center);
    tray_container.set_visible(false);
    tray_container
}

/// Four-column grid shared by the compact row and the revealed rows. The
/// fourth column is reserved for the temperature widget in the first row and
/// keeps every row the same width.
pub(crate) fn build_tray_grid() -> gtk4::Grid {
    let grid = gtk4::Grid::new();
    grid.set_column_spacing(6);
    grid.set_row_spacing(6);
    grid.set_column_homogeneous(true);
    grid.set_row_homogeneous(true);
    grid.set_halign(gtk4::Align::End);
    grid.set_valign(gtk4::Align::Start);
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
    fn compact_and_overflow_rows_partition_the_items() {
        assert_eq!(collapsed_tray_items(&items(2)), &[0, 1]);
        assert!(overflow_tray_items(&items(2)).is_empty());
        assert_eq!(collapsed_tray_items(&items(3)), &[0, 1, 2]);
        assert!(overflow_tray_items(&items(3)).is_empty());
        assert_eq!(collapsed_tray_items(&items(7)), &[0, 1, 2]);
        assert_eq!(overflow_tray_items(&items(7)), &[3, 4, 5, 6]);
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
    fn only_more_than_three_icons_can_expand_the_tray() {
        let now = Instant::now();
        let hovered = TrayVisibility {
            pointer_in_tray: true,
            ..Default::default()
        };

        for count in 0..=TRAY_ICONS_PER_ROW {
            assert!(!should_expand(count, &hovered, now));
        }

        for count in TRAY_ICONS_PER_ROW + 1..=9 {
            assert!(should_expand(count, &hovered, now));
        }

        // Even with many icons, leaving the tray folds it back up.
        assert!(!should_expand(7, &TrayVisibility::default(), now));
    }
}
