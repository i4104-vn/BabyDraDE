use gtk4::gdk::prelude::GdkCairoContextExt;
use services::desktop::DesktopEntry;
use smithay::utils::{Logical, Point};
use ui_kit::drawing::{app_color, draw_text, fit_text, paint_rounded, set_bold_font};

use super::{
    DesktopMenu, DesktopOverlay, MenuKind, GRID_PAD_X, GRID_PAD_Y, ICON_HEIGHT, ICON_SIZE,
    ICON_WIDTH, MENU_PAD_Y, MENU_ROW_HEIGHT, MENU_WIDTH,
};

impl DesktopOverlay {
    pub(super) fn draw(&self, context: &cairo::Context) -> Result<(), cairo::Error> {
        self.draw_wallpaper(context)?;
        for (index, entry) in self.entries.iter().enumerate() {
            self.draw_entry(context, index, entry)?;
        }
        if let Some(menu) = self.menu.as_ref() {
            self.draw_menu(context, menu)?;
        }
        Ok(())
    }

    fn draw_wallpaper(&self, context: &cairo::Context) -> Result<(), cairo::Error> {
        context.set_source_rgb(0.02, 0.025, 0.04);
        context.paint()?;
        let Some(pixbuf) = self.wallpaper.as_ref() else {
            return Ok(());
        };
        let width = self.logical_size.0;
        let height = self.logical_size.1;
        let pixbuf_width = pixbuf.width() as f64;
        let pixbuf_height = pixbuf.height() as f64;
        if pixbuf_width <= 0.0 || pixbuf_height <= 0.0 {
            return Ok(());
        }

        let fit = (width / pixbuf_width).max(height / pixbuf_height);
        let draw_width = pixbuf_width * fit;
        let draw_height = pixbuf_height * fit;
        context.save()?;
        context.translate((width - draw_width) / 2.0, (height - draw_height) / 2.0);
        context.scale(fit, fit);
        context.set_source_pixbuf(pixbuf, 0.0, 0.0);
        context.paint()?;
        context.restore()
    }

    fn draw_entry(
        &self,
        context: &cairo::Context,
        index: usize,
        entry: &DesktopEntry,
    ) -> Result<(), cairo::Error> {
        let (x, y) = self.entry_position(index, entry);
        if self.selected == Some(index) {
            paint_rounded(
                context,
                x,
                y,
                ICON_WIDTH,
                ICON_HEIGHT,
                10.0,
                (0.38, 0.56, 0.82, 0.33),
                Some((0.65, 0.78, 0.98, 0.65)),
            )?;
        }

        let icon_x = x + (ICON_WIDTH - ICON_SIZE) / 2.0;
        if let Some(Some(icon)) = self.icons.get(index) {
            let icon_width = icon.width().max(1) as f64;
            let icon_height = icon.height().max(1) as f64;
            context.save()?;
            context.translate(icon_x, y + 6.0);
            context.scale(ICON_SIZE / icon_width, ICON_SIZE / icon_height);
            context.set_source_pixbuf(icon, 0.0, 0.0);
            context.paint()?;
            context.restore()?;
        } else {
            let color = app_color(&entry.icon_name);
            paint_rounded(
                context,
                icon_x,
                y + 6.0,
                ICON_SIZE,
                ICON_SIZE,
                12.0,
                (color.0, color.1, color.2, 0.96),
                Some((1.0, 1.0, 1.0, 0.42)),
            )?;
            let glyph = if entry.is_dir { "▰" } else { "•" };
            set_bold_font(context, 28.0);
            let extents = context.text_extents(glyph)?;
            draw_text(
                context,
                glyph,
                icon_x + (ICON_SIZE - extents.x_advance()) / 2.0,
                y + 6.0 + (ICON_SIZE + extents.height()) / 2.0,
                (1.0, 1.0, 1.0, 0.92),
            )?;
        }

        set_bold_font(context, 12.0);
        let label = fit_text(context, &entry.name, ICON_WIDTH - 10.0)?;
        let text_width = context.text_extents(&label)?.x_advance();
        let label_x = x + (ICON_WIDTH - text_width) / 2.0;
        let baseline = y + 76.0;
        paint_rounded(
            context,
            x + 2.0,
            baseline - 14.0,
            ICON_WIDTH - 4.0,
            20.0,
            5.0,
            (0.02, 0.025, 0.04, 0.55),
            None,
        )?;
        draw_text(context, &label, label_x, baseline, (1.0, 1.0, 1.0, 0.98))
    }

    fn draw_menu(&self, context: &cairo::Context, menu: &DesktopMenu) -> Result<(), cairo::Error> {
        let labels = Self::menu_labels(&menu.kind);
        let (x, y) = self.clamp_menu_position(menu.position, labels.len());
        let height = labels.len() as f64 * MENU_ROW_HEIGHT + MENU_PAD_Y * 2.0;
        paint_rounded(
            context,
            x,
            y,
            MENU_WIDTH,
            height,
            10.0,
            (0.10, 0.11, 0.15, 0.97),
            Some((0.75, 0.78, 0.86, 0.22)),
        )?;
        for (index, label) in labels.iter().enumerate() {
            let baseline = y + MENU_PAD_Y + index as f64 * MENU_ROW_HEIGHT + 20.0;
            set_bold_font(context, 13.0);
            draw_text(context, label, x + 14.0, baseline, (0.94, 0.95, 0.98, 0.98))?;
        }
        Ok(())
    }

    pub(super) fn entry_position(&self, index: usize, entry: &DesktopEntry) -> (f64, f64) {
        if let Some(position) = services::config::desktop_layout::get_position(&entry.name) {
            return (position.0 as f64, position.1 as f64);
        }
        let max_rows = ((self.logical_size.1 - GRID_PAD_Y - 20.0) / ICON_HEIGHT).max(1.0) as usize;
        let column = index / max_rows;
        let row = index % max_rows;
        (
            GRID_PAD_X + column as f64 * (ICON_WIDTH + 12.0),
            GRID_PAD_Y + row as f64 * ICON_HEIGHT,
        )
    }

    pub(super) fn clamp_menu_position(
        &self,
        position: Point<f64, Logical>,
        item_count: usize,
    ) -> (f64, f64) {
        let height = item_count as f64 * MENU_ROW_HEIGHT + MENU_PAD_Y * 2.0;
        (
            position
                .x
                .clamp(0.0, (self.logical_size.0 - MENU_WIDTH).max(0.0)),
            position
                .y
                .clamp(0.0, (self.logical_size.1 - height).max(0.0)),
        )
    }

    pub(super) fn menu_labels(kind: &MenuKind) -> &'static [&'static str] {
        match kind {
            MenuKind::Entry { .. } => &["Open", "Copy", "Cut", "Move to Trash", "Properties"],
            MenuKind::Background => &[
                "New Folder",
                "New Document",
                "Sort By Name",
                "Change Wallpaper...",
                "Open in Terminal",
            ],
        }
    }
}
