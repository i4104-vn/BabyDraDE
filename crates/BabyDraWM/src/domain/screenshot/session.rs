use super::{Drawing, Tool};
use common::constants::screenshot::{MIN_SHAPE_SIZE, STROKE_POINT_SPACING_SQUARED, STROKE_WIDTHS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SelectionFinish {
    Kept,
    Cleared,
}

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

    pub(crate) fn clear_selection(&mut self) {
        self.has_selection = false;
        self.crop_x = 0.0;
        self.crop_y = 0.0;
        self.crop_w = 0.0;
        self.crop_h = 0.0;
    }

    pub(crate) fn finish_selection(&mut self) -> SelectionFinish {
        self.is_selecting = false;
        if self.crop_w > MIN_SHAPE_SIZE && self.crop_h > MIN_SHAPE_SIZE {
            self.current_tool = Tool::Pen;
            SelectionFinish::Kept
        } else {
            self.clear_selection();
            SelectionFinish::Cleared
        }
    }

    pub(crate) fn commit_active(&mut self) {
        let drawing = match self.current_tool {
            Tool::Pen => self
                .active_stroke
                .take()
                .and_then(|points| Drawing::stroke(points, self.current_color, self.current_width)),
            Tool::Rect => self.active_rect.take().and_then(|(x, y, w, h)| {
                Drawing::rect(x, y, w, h, self.current_color, self.current_width)
            }),
            Tool::Ellipse => self.active_rect.take().and_then(|(x, y, w, h)| {
                Drawing::ellipse(x, y, w, h, self.current_color, self.current_width)
            }),
            Tool::Blur => self
                .active_rect
                .take()
                .and_then(|(x, y, w, h)| Drawing::blur(x, y, w, h)),
            Tool::Line => self.active_line.take().and_then(|(x1, y1, x2, y2)| {
                Drawing::line(x1, y1, x2, y2, self.current_color, self.current_width)
            }),
            Tool::Arrow => self.active_line.take().and_then(|(x1, y1, x2, y2)| {
                Drawing::arrow(x1, y1, x2, y2, self.current_color, self.current_width)
            }),
            Tool::Select | Tool::Eraser => None,
        };
        if let Some(drawing) = drawing {
            self.drawings.push(drawing);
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

    pub(crate) fn contains_in_crop(&self, x: f64, y: f64) -> bool {
        x >= self.crop_x
            && x <= self.crop_x + self.crop_w
            && y >= self.crop_y
            && y <= self.crop_y + self.crop_h
    }

    pub(crate) fn begin_interaction(&mut self, start_x: f64, start_y: f64) -> bool {
        if !self.has_selection {
            self.current_tool = Tool::Select;
        }
        if self.has_selection
            && self.current_tool != Tool::Select
            && !self.contains_in_crop(start_x, start_y)
        {
            return false;
        }

        self.selected_drawing = None;
        self.drag_start_x = start_x;
        self.drag_start_y = start_y;

        match self.current_tool {
            Tool::Select => {
                self.is_selecting = true;
                self.has_selection = true;
                self.crop_x = start_x;
                self.crop_y = start_y;
                self.crop_w = 0.0;
                self.crop_h = 0.0;
            }
            Tool::Pen => {
                self.active_stroke = Some(vec![(start_x, start_y)]);
            }
            Tool::Rect | Tool::Ellipse | Tool::Blur => {
                self.active_rect = Some((start_x, start_y, 0.0, 0.0));
            }
            Tool::Line | Tool::Arrow => {
                self.active_line = Some((start_x, start_y, start_x, start_y));
            }
            Tool::Eraser => {
                self.erase_at(start_x, start_y);
            }
        }
        true
    }

    pub(crate) fn update_interaction(&mut self, offset_x: f64, offset_y: f64) {
        match self.current_tool {
            Tool::Select => {
                if self.is_selecting {
                    self.crop_x = self.drag_start_x.min(self.drag_start_x + offset_x);
                    self.crop_y = self.drag_start_y.min(self.drag_start_y + offset_y);
                    self.crop_w = offset_x.abs();
                    self.crop_h = offset_y.abs();
                }
            }
            Tool::Pen => {
                let start_x = self.drag_start_x;
                let start_y = self.drag_start_y;
                if let Some(points) = &mut self.active_stroke {
                    let last = points.last().copied().unwrap_or((0.0, 0.0));
                    let next = (start_x + offset_x, start_y + offset_y);
                    if (last.0 - next.0).powi(2) + (last.1 - next.1).powi(2)
                        > STROKE_POINT_SPACING_SQUARED
                    {
                        points.push(next);
                    }
                }
            }
            Tool::Rect | Tool::Ellipse | Tool::Blur => {
                let rx = self.drag_start_x.min(self.drag_start_x + offset_x);
                let ry = self.drag_start_y.min(self.drag_start_y + offset_y);
                self.active_rect = Some((rx, ry, offset_x.abs(), offset_y.abs()));
            }
            Tool::Line | Tool::Arrow => {
                if let Some(line) = &mut self.active_line {
                    line.2 = self.drag_start_x + offset_x;
                    line.3 = self.drag_start_y + offset_y;
                }
            }
            Tool::Eraser => {}
        }
    }
}
