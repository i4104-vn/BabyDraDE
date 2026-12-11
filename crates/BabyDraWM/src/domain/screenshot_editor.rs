use common::constants::screenshot::{
    MIN_LINE_LENGTH, MIN_SHAPE_SIZE, SEGMENT_HIT_PAD, SHAPE_HIT_PAD, STROKE_PADDING,
    STROKE_POINT_SPACING_SQUARED, STROKE_WIDTHS,
};

#[derive(Clone)]
pub(crate) enum Drawing {
    Stroke {
        points: Vec<(f64, f64)>,
        color: (f64, f64, f64),
        width: f64,
    },
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Ellipse {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Arrow {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Blur {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
}

impl Drawing {
    pub(crate) fn stroke(
        points: Vec<(f64, f64)>,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        (points.len() >= 2).then_some(Self::Stroke {
            points,
            color,
            width,
        })
    }

    pub(crate) fn rect(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Rect {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    pub(crate) fn ellipse(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Ellipse {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    pub(crate) fn line(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_line_sized(x1, y1, x2, y2).then_some(Self::Line {
            x1,
            y1,
            x2,
            y2,
            color,
            width,
        })
    }

    pub(crate) fn arrow(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_line_sized(x1, y1, x2, y2).then_some(Self::Arrow {
            x1,
            y1,
            x2,
            y2,
            color,
            width,
        })
    }

    pub(crate) fn blur(x: f64, y: f64, w: f64, h: f64) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Blur { x, y, w, h })
    }

    pub(crate) fn bounds(&self) -> (f64, f64, f64, f64) {
        match self {
            Drawing::Stroke { points, .. } if points.is_empty() => (0.0, 0.0, 0.0, 0.0),
            Drawing::Stroke { points, width, .. } => {
                let pad = width.max(STROKE_PADDING);
                let mut min = (f64::MAX, f64::MAX);
                let mut max = (f64::MIN, f64::MIN);
                for (x, y) in points {
                    min.0 = min.0.min(*x);
                    min.1 = min.1.min(*y);
                    max.0 = max.0.max(*x);
                    max.1 = max.1.max(*y);
                }
                (
                    min.0 - pad,
                    min.1 - pad,
                    max.0 - min.0 + pad * 2.0,
                    max.1 - min.1 + pad * 2.0,
                )
            }
            Drawing::Rect { x, y, w, h, .. }
            | Drawing::Ellipse { x, y, w, h, .. }
            | Drawing::Blur { x, y, w, h } => (*x, *y, *w, *h),
            Drawing::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            }
            | Drawing::Arrow {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            } => {
                let pad = width.max(STROKE_PADDING);
                (
                    x1.min(*x2) - pad,
                    y1.min(*y2) - pad,
                    (x1 - x2).abs() + pad * 2.0,
                    (y1 - y2).abs() + pad * 2.0,
                )
            }
        }
    }

    pub(crate) fn hit_test(&self, px: f64, py: f64) -> bool {
        match self {
            Drawing::Stroke { points, width, .. } => {
                let threshold = (width / 2.0 + SEGMENT_HIT_PAD).powi(2);
                points
                    .iter()
                    .any(|(x, y)| (px - x).powi(2) + (py - y).powi(2) <= threshold)
            }
            Drawing::Rect {
                x, y, w, h, width, ..
            } => {
                let t = width / 2.0 + SHAPE_HIT_PAD;
                near_rect_outline(px, py, *x, *y, *w, *h, t)
            }
            Drawing::Ellipse {
                x, y, w, h, width, ..
            } => {
                let rx = w / 2.0;
                let ry = h / 2.0;
                if rx <= 0.0 || ry <= 0.0 {
                    return false;
                }
                let nx = (px - (x + rx)) / rx;
                let ny = (py - (y + ry)) / ry;
                let dist = (nx * nx + ny * ny).sqrt();
                ((dist - 1.0).abs() * rx.min(ry)) <= width / 2.0 + SHAPE_HIT_PAD
            }
            Drawing::Blur { x, y, w, h } => px >= *x && px <= x + w && py >= *y && py <= y + h,
            Drawing::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            }
            | Drawing::Arrow {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            } => distance_to_segment(px, py, *x1, *y1, *x2, *y2) <= width / 2.0 + SEGMENT_HIT_PAD,
        }
    }
}

fn is_shape_sized(w: f64, h: f64) -> bool {
    w > MIN_SHAPE_SIZE && h > MIN_SHAPE_SIZE
}

fn is_line_sized(x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    (x2 - x1).hypot(y2 - y1) > MIN_LINE_LENGTH
}

fn near_rect_outline(px: f64, py: f64, x: f64, y: f64, w: f64, h: f64, t: f64) -> bool {
    let inside_x = px >= x - t && px <= x + w + t;
    let inside_y = py >= y - t && py <= y + h + t;
    let on_left = (px - x).abs() <= t;
    let on_right = (px - (x + w)).abs() <= t;
    let on_top = (py - y).abs() <= t;
    let on_bottom = (py - (y + h)).abs() <= t;
    (inside_y && (on_left || on_right)) || (inside_x && (on_top || on_bottom))
}

pub(crate) fn distance_to_segment(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return ((px - x1).powi(2) + (py - y1).powi(2)).sqrt();
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Tool {
    Select,
    Pen,
    Rect,
    Ellipse,
    Line,
    Arrow,
    Blur,
    Eraser,
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shapes_below_the_minimum_size() {
        assert!(Drawing::rect(0.0, 0.0, 5.0, 10.0, (1.0, 0.0, 0.0), 3.0).is_none());
        assert!(Drawing::rect(0.0, 0.0, 6.0, 10.0, (1.0, 0.0, 0.0), 3.0).is_some());
        assert!(Drawing::blur(0.0, 0.0, 10.0, 5.0).is_none());
    }

    #[test]
    fn rejects_short_lines() {
        assert!(Drawing::line(0.0, 0.0, 8.0, 0.0, (1.0, 0.0, 0.0), 3.0).is_none());
        assert!(Drawing::arrow(0.0, 0.0, 8.1, 0.0, (1.0, 0.0, 0.0), 3.0).is_some());
    }

    #[test]
    fn stroke_bounds_include_padding() {
        let drawing =
            Drawing::stroke(vec![(10.0, 20.0), (30.0, 40.0)], (1.0, 0.0, 0.0), 3.0).unwrap();
        assert_eq!(drawing.bounds(), (2.0, 12.0, 36.0, 36.0));
    }

    #[test]
    fn hit_test_matches_rect_outline_and_blur_area() {
        let rect = Drawing::rect(10.0, 10.0, 100.0, 50.0, (1.0, 0.0, 0.0), 4.0).unwrap();
        assert!(rect.hit_test(10.0, 35.0));
        assert!(!rect.hit_test(60.0, 35.0));

        let blur = Drawing::blur(10.0, 10.0, 100.0, 50.0).unwrap();
        assert!(blur.hit_test(60.0, 35.0));
        assert!(!blur.hit_test(5.0, 5.0));
    }

    #[test]
    fn finish_selection_clears_a_tiny_crop() {
        let mut session = EditorSession::new();
        assert!(session.begin_interaction(10.0, 10.0));
        session.update_interaction(2.0, 2.0);
        assert_eq!(session.finish_selection(), SelectionFinish::Cleared);
        assert!(!session.has_selection);
        assert_eq!(session.crop_w, 0.0);
    }

    #[test]
    fn finish_selection_keeps_a_real_crop_and_switches_to_pen() {
        let mut session = EditorSession::new();
        assert!(session.begin_interaction(10.0, 10.0));
        session.update_interaction(100.0, 50.0);
        assert_eq!(session.finish_selection(), SelectionFinish::Kept);
        assert!(session.contains_in_crop(50.0, 30.0));
        assert_eq!(session.current_tool, Tool::Pen);
    }

    #[test]
    fn commit_active_pushes_the_drawing_and_clears_the_preview() {
        let mut session = EditorSession::new();
        session.current_tool = Tool::Rect;
        session.active_rect = Some((0.0, 0.0, 100.0, 50.0));
        session.commit_active();
        assert_eq!(session.drawings.len(), 1);
        assert!(session.active_rect.is_none());
    }

    #[test]
    fn erase_at_adjusts_the_selected_index() {
        let mut session = EditorSession::new();
        session
            .drawings
            .push(Drawing::rect(10.0, 10.0, 100.0, 50.0, (1.0, 0.0, 0.0), 4.0).unwrap());
        session
            .drawings
            .push(Drawing::rect(200.0, 10.0, 100.0, 50.0, (0.0, 1.0, 0.0), 4.0).unwrap());
        session.selected_drawing = Some(1);
        session.erase_at(10.0, 35.0);
        assert_eq!(session.drawings.len(), 1);
        assert_eq!(session.selected_drawing, Some(0));
    }
}
