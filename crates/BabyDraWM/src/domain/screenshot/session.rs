use super::{Drawing, DrawingExt, Tool};
use common::constants::screenshot::STROKE_WIDTHS;

pub(crate) struct EditorSession {
    pub(crate) crop_x: f64,
    pub(crate) crop_y: f64,
    pub(crate) crop_w: f64,
    pub(crate) crop_h: f64,
    pub(crate) canvas_w: f64,
    pub(crate) canvas_h: f64,
    pub(crate) has_selection: bool,
    pub(crate) drag_start_x: f64,
    pub(crate) drag_start_y: f64,
    pub(crate) is_selecting: bool,
    pub(crate) current_tool: Tool,
    pub(crate) current_shape: Tool,
    pub(crate) current_color: (f64, f64, f64),
    pub(crate) current_width: f64,
    pub(crate) drawings: Vec<Drawing>,
    pub(crate) selected_drawing: Option<usize>,
    pub(crate) active_stroke: Option<Vec<(f64, f64)>>,
    pub(crate) active_rect: Option<(f64, f64, f64, f64)>,
    pub(crate) active_line: Option<(f64, f64, f64, f64)>,
}

impl EditorSession {
    pub(crate) fn new() -> Self {
        Self {
            crop_x: 0.0,
            crop_y: 0.0,
            crop_w: 0.0,
            crop_h: 0.0,
            canvas_w: 0.0,
            canvas_h: 0.0,
            has_selection: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            is_selecting: false,
            current_tool: Tool::Select,
            current_shape: Tool::Rect,
            current_color: (0.93, 0.15, 0.15),
            current_width: STROKE_WIDTHS[1],
            drawings: Vec::new(),
            selected_drawing: None,
            active_stroke: None,
            active_rect: None,
            active_line: None,
        }
    }

    pub(crate) fn reset_annotations(&mut self) {
        self.clear_selection();
        self.drawings.clear();
        self.selected_drawing = None;
        self.active_stroke = None;
        self.active_rect = None;
        self.active_line = None;
        self.current_tool = Tool::Select;
    }

    pub(crate) fn pick(&mut self, px: f64, py: f64) -> bool {
        let found = self.drawings.iter().rposition(|d| d.hit_test(px, py));
        self.selected_drawing = found;
        found.is_some()
    }

    pub(crate) fn delete_selected(&mut self) {
        if let Some(idx) = self.selected_drawing.take() {
            if idx < self.drawings.len() {
                self.drawings.remove(idx);
            }
        }
    }

    pub(crate) fn erase_at(&mut self, x: f64, y: f64) {
        if let Some(idx) = self.drawings.iter().rposition(|d| d.hit_test(x, y)) {
            self.drawings.remove(idx);
            self.selected_drawing = match self.selected_drawing {
                Some(sel) if sel > idx => Some(sel - 1),
                Some(sel) if sel == idx => None,
                other => other,
            };
        }
    }
}
