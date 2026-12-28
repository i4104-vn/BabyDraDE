pub mod components;
pub mod drawing;
pub mod icons;
pub mod layer_shell;
pub mod locale;
pub mod style;
pub mod theme;
pub use components::{
    any_open, badge, button, clamp_to_bounds, compute_depth, context_menu, create_color_btn,
    create_icon_button, create_popover, create_popover_raw, create_slider_header,
    create_square_tile, create_toggle_tile, create_wifi_net_icon, disc, dock, draw_dock,
    draw_edge_gesture, edge_bulge_path, edge_gesture, file_chooser, fit_popover,
    fit_popover_at_point, fit_popover_below, fit_popover_default, fit_popover_with_policy,
    fit_rect, fit_rect_with_policy, flip_position, icon, max_popover_height, max_popover_width,
    misc, modals, monitor_rect_for, native_rect_for, offset_for_rect, overlay, pill,
    pointing_rect_for, popover, popover_rect_from_pointing, popup_fit, popup_fit_below,
    popup_fit_below_aligned, rect_for_position, separator, show, slider, tile, update_toggle_state,
    visual_center, widget_rect, Badge, CardTooltip, CircularDisc, ColorButtonContext, ContextMenu,
    ContextMenuBuilder, CrossAlign, DockLayout, DockSide, DockState, EdgeGestureShape,
    EdgeGestureSide, EdgeGestureState, EdgeGestureStyle, FitPolicy, FluentButton, FluentPopover,
    Icon, IconButtonContext, PillBox, PillSlider, PopoverFit, ScreenRect, ToggleTileContext,
    TooltipAlign, TooltipPopover, TooltipRow, VerticalSeparator, ANCHOR_GAP,
    DEFAULT_EDGE_GESTURE_LENGTH, DEFAULT_EDGE_GESTURE_MAX_DEPTH, EDGE_MARGIN,
};
pub use drawing::{
    app_color, apply_circular_mask, battery, cairo, chart, crop_circle, crop_square,
    crop_square_pixbuf, docked_panel_path, draw_cairo_battery, draw_cairo_ethernet_desktop,
    draw_docked_panel, draw_metric_chart, draw_text, ethernet, fit_text, get_battery_rgb, image,
    paint_rounded, rounded_rect, set_bold_font,
};
pub use icons::{
    get_app_icon_pixbuf, get_app_icon_pixbuf_any, get_app_icon_pixbuf_any_for_window,
    get_app_icon_pixbuf_any_for_window_pid, get_app_icon_pixbuf_for_window,
    get_app_icon_pixbuf_for_window_pid, get_fallback_icon, get_icon, get_icon_colored,
    get_icon_pixbuf_from_filesystem, get_logo_png, get_theme_icon_pixbuf, get_theme_or_svg_icon,
    pixbuf_from_gicon, resolve_app_gicon, resolve_app_gicon_for_window,
    resolve_app_gicon_for_window_pid, resolve_app_icon_name, resolve_app_icon_name_for_window,
    resolve_app_icon_name_for_window_pid, set_fallback_icon, set_image_from_icon, volume_icon_for,
    wifi_icon_for_level, wifi_icon_for_strength,
};
pub use locale::watch_locale_change;
pub use services::i18n;
pub use services::i18n::trans;
pub use style::load_ui_kit_styles;
pub use theme::{init_theme, is_dark_mode, set_dark_mode};
