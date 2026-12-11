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
    let drawing = Drawing::stroke(vec![(10.0, 20.0), (30.0, 40.0)], (1.0, 0.0, 0.0), 3.0).unwrap();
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
