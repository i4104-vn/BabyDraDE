use crate::adapters::inbound::compositor::modules::shell::screenshot::models::EditorState;

pub(super) fn pick_drawing(s: &mut EditorState, px: f64, py: f64) -> bool {
    let found = s.drawings.iter().rposition(|d| d.hit_test(px, py));
    s.selected_drawing = found;
    found.is_some()
}

pub(crate) fn delete_selected(s: &mut EditorState) {
    if let Some(idx) = s.selected_drawing.take() {
        if idx < s.drawings.len() {
            s.drawings.remove(idx);
        }
    }
}

pub(super) fn erase_at(s: &mut EditorState, x: f64, y: f64) {
    if let Some(idx) = s.drawings.iter().rposition(|d| d.hit_test(x, y)) {
        s.drawings.remove(idx);
        s.selected_drawing = match s.selected_drawing {
            Some(sel) if sel > idx => Some(sel - 1),
            Some(sel) if sel == idx => None,
            other => other,
        };
    }
}
