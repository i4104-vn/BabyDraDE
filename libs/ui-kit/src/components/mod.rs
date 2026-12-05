pub mod dock;
pub mod edge_gesture;
pub mod file_chooser;
pub mod misc;
pub mod overlay;

pub mod modals {
    pub use crate::components::file_chooser::show;

    pub mod file_chooser {
        pub use crate::components::file_chooser::show;
    }
}

pub use dock::{draw_dock, visual_center, DockLayout, DockSide, DockState};
pub use edge_gesture::{
    compute_depth, draw_edge_gesture, edge_bulge_path, EdgeGestureShape, EdgeGestureSide,
    EdgeGestureState, EdgeGestureStyle, DEFAULT_EDGE_GESTURE_LENGTH,
    DEFAULT_EDGE_GESTURE_MAX_DEPTH,
};
pub use file_chooser::show;
pub use misc::{
    badge, button, create_color_btn, create_icon_button, create_slider_header, create_square_tile,
    create_toggle_tile, create_wifi_net_icon, disc, icon, pill, separator, slider, tile,
<<<<<<< HEAD
    update_toggle_state, Badge, CircularDisc, ColorButtonContext, FluentButton, Icon,
    IconButtonContext, PillBox, PillSlider, ToggleTileContext, VerticalSeparator,
=======
    update_toggle_state, wrap_with_spotlight, Badge, CircularDisc, ColorButtonContext,
    FluentButton, Icon, IconButtonContext, PillBox, PillSlider, SettingsSlider, ToggleTileContext,
    VerticalSeparator,
>>>>>>> refs/remotes/origin/main
};
pub use overlay::{
    any_open, clamp_to_bounds, context_menu, create_popover, fit_popover, fit_popover_at_point,
    fit_popover_below, fit_popover_default, fit_popover_with_policy, fit_rect,
    fit_rect_with_policy, flip_position, max_popover_height, max_popover_width, monitor_rect_for,
    native_rect_for, offset_for_rect, pointing_rect_for, popover, popover_rect_from_pointing,
    popup_fit, popup_fit_below, popup_fit_below_aligned, rect_for_position, widget_rect,
    CardTooltip, ContextMenu, ContextMenuBuilder, CrossAlign, FitPolicy, FluentPopover, PopoverFit,
    ScreenRect, TooltipAlign, TooltipPopover, TooltipRow, ANCHOR_GAP, EDGE_MARGIN,
};
