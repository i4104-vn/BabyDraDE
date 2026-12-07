use smithay::{
    input::pointer::CursorIcon,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
};

pub(crate) fn resize_cursor_icon(edges: ResizeEdge) -> CursorIcon {
    match edges {
        ResizeEdge::TopLeft => CursorIcon::NwResize,
        ResizeEdge::TopRight => CursorIcon::NeResize,
        ResizeEdge::BottomLeft => CursorIcon::SwResize,
        ResizeEdge::BottomRight => CursorIcon::SeResize,
        ResizeEdge::Top => CursorIcon::NResize,
        ResizeEdge::Bottom => CursorIcon::SResize,
        ResizeEdge::Left => CursorIcon::WResize,
        ResizeEdge::Right => CursorIcon::EResize,
        _ => CursorIcon::AllResize,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_map_to_directional_icons() {
        assert_eq!(
            resize_cursor_icon(ResizeEdge::TopLeft),
            CursorIcon::NwResize
        );
        assert_eq!(resize_cursor_icon(ResizeEdge::Right), CursorIcon::EResize);
        assert_eq!(resize_cursor_icon(ResizeEdge::None), CursorIcon::AllResize);
    }
}
