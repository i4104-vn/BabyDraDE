//! Editor window assembly: overlay layout, canvas, and toolbar placement.

use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::toolbar;
use super::ToolbarContext;
use crate::modules::shell::screenshot::editor::canvas::{draw_editor_canvas, setup_editor_gest};
use crate::modules::shell::screenshot::editor::models::EditorState;
use crate::modules::shell::screenshot::editor::setup_editor_keys;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

/// Loads the captured image, preferring the uncompressed RGBA preview.
fn load_pixbuf(
    temp_path: &str,
    raw_pixels: Option<(&str, i32, i32)>,
) -> Option<gdk_pixbuf::Pixbuf> {
    if let Some((path, width, height)) = raw_pixels {
        if width > 0 && height > 0 {
            let expected = (width as usize) * (height as usize) * 4;
            if let Ok(bytes) = std::fs::read(path) {
                if bytes.len() == expected {
                    let _ = std::fs::remove_file(path);
                    return Some(gdk_pixbuf::Pixbuf::from_mut_slice(
                        bytes,
                        gdk_pixbuf::Colorspace::Rgb,
                        true,
                        8,
                        width,
                        height,
                        width * 4,
                    ));
                }
            }
            tracing::warn!("[screenshot] raw preview unusable, falling back to PNG");
        }
    }
    gdk_pixbuf::Pixbuf::from_file(temp_path).ok()
}

/// Builds the screenshot editor window: overlay layout, cached canvas and toolbars.
///
/// # Arguments
/// * `app` - GTK application that owns the window.
/// * `temp_path` - Path to the captured image to annotate.
/// * `raw_pixels` - Optional raw RGBA preview `(path, width, height)`.
///
/// # Returns
/// The configured editor window, or a bare window when the image cannot be loaded.
pub fn build_editor_ui(
    app: &gtk4::Application,
    temp_path: &str,
    raw_pixels: Option<(&str, i32, i32)>,
) -> gtk4::ApplicationWindow {
    let pixbuf = match load_pixbuf(temp_path, raw_pixels) {
        Some(pb) => pb,
        None => return gtk4::ApplicationWindow::new(app),
    };

    let state = Rc::new(RefCell::new(EditorState::new(pixbuf)));
    let window = gtk4::ApplicationWindow::new(app);

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Overlay,
            keyboard_mode: KeyboardMode::Exclusive,
            exclusive_zone: -1,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some("babydra-screenshot"),
        },
    );
    window.add_css_class("screenshot-window");

    let overlay = gtk4::Overlay::new();
    window.set_child(Some(&overlay));

    let drawing_area = setup_canvas(&state, &overlay);

    let toolbar_wrapper = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    toolbar_wrapper.set_halign(gtk4::Align::Center);
    toolbar_wrapper.set_valign(gtk4::Align::End);
    toolbar_wrapper.set_margin_bottom(30);
    toolbar_wrapper.set_visible(false); // Hidden initially

    let anim_generation = Rc::new(Cell::new(0u64));

    let ctx = ToolbarContext {
        state: state.clone(),
        window: window.clone(),
        canvas: drawing_area.clone(),
        wrapper: toolbar_wrapper.clone(),
        anim_generation: anim_generation.clone(),
    };
    let parts = toolbar::build(&ctx);
    toolbar_wrapper.append(&parts.action_bar);
    overlay.add_overlay(&toolbar_wrapper);

    setup_editor_gest(
        &drawing_area,
        state.clone(),
        &toolbar_wrapper,
        &parts.pen,
        &parts.color_popover,
        anim_generation,
    );
    setup_editor_keys(&window, state.clone(), &drawing_area);

    window
}

/// Creates the drawing area and connects its cached canvas render callback.
///
/// # Arguments
///
/// * `state` - Shared editor state read by the draw function.
/// * `overlay` - Container that receives the canvas as its child.
///
/// # Returns
///
/// The configured drawing area.
fn setup_canvas(state: &Rc<RefCell<EditorState>>, overlay: &gtk4::Overlay) -> gtk4::DrawingArea {
    let drawing_area = gtk4::DrawingArea::new();
    drawing_area.set_hexpand(true);
    drawing_area.set_vexpand(true);
    overlay.set_child(Some(&drawing_area));

    let state_draw = state.clone();
    let canvas_scale = drawing_area.clone();
    let layer_cache: super::super::canvas::SharedCache = Rc::new(RefCell::new(None));
    drawing_area.set_draw_func(move |_, cr, width, height| {
        let scale_factor = canvas_scale.scale_factor();
        {
            let mut s_mut = state_draw.borrow_mut();
            s_mut.canvas_w = width as f64;
            s_mut.canvas_h = height as f64;
        }
        let s = state_draw.borrow();
        draw_editor_canvas(
            cr,
            &s,
            width as f64,
            height as f64,
            &layer_cache,
            scale_factor,
        );
    });

    drawing_area
}
