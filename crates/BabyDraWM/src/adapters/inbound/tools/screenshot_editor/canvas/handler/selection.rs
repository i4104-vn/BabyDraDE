use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;

pub(super) fn pick_drawing(s: &mut EditorState, px: f64, py: f64) -> bool {
    s.pick(px, py)
}

pub(crate) fn delete_selected(s: &mut EditorState) {
    s.delete_selected();
}
