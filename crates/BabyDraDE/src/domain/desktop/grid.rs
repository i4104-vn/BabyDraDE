use common::constants::desktop::{
    DESKTOP_GRID_BOTTOM_INSET, DESKTOP_GRID_ICON_GAP, DESKTOP_GRID_ICON_HEIGHT,
    DESKTOP_GRID_ICON_WIDTH, DESKTOP_GRID_MIN_ROWS, DESKTOP_GRID_MIN_WINDOW_HEIGHT,
    DESKTOP_GRID_PAD_X, DESKTOP_GRID_PAD_Y, DESKTOP_GRID_TOP_INSET,
};

pub fn max_rows(window_height: i32) -> usize {
    let height = f64::from(window_height).max(DESKTOP_GRID_MIN_WINDOW_HEIGHT);
    ((height - DESKTOP_GRID_TOP_INSET - DESKTOP_GRID_BOTTOM_INSET) / DESKTOP_GRID_ICON_HEIGHT)
        .max(DESKTOP_GRID_MIN_ROWS as f64) as usize
}

pub fn default_position(index: usize, rows: usize) -> (f64, f64) {
    let rows = rows.max(DESKTOP_GRID_MIN_ROWS);
    let column = index / rows;
    let row = index % rows;
    (
        DESKTOP_GRID_PAD_X + column as f64 * (DESKTOP_GRID_ICON_WIDTH + DESKTOP_GRID_ICON_GAP),
        DESKTOP_GRID_PAD_Y + row as f64 * DESKTOP_GRID_ICON_HEIGHT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_use_the_minimum_window_height_for_small_windows() {
        assert_eq!(max_rows(0), 5);
        assert_eq!(max_rows(480), 5);
    }

    #[test]
    fn rows_grow_with_the_window_height() {
        assert_eq!(max_rows(700), 6);
        assert_eq!(max_rows(1000), 9);
    }

    #[test]
    fn positions_fill_columns_before_moving_right() {
        assert_eq!(default_position(0, 5), (16.0, 48.0));
        assert_eq!(default_position(4, 5), (16.0, 448.0));
        assert_eq!(default_position(5, 5), (118.0, 48.0));
    }

    #[test]
    fn zero_rows_are_clamped_to_one() {
        assert_eq!(default_position(2, 0), default_position(2, 1));
    }
}
