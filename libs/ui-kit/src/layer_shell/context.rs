
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};

#[derive(Debug, Clone, Copy)]
pub struct LayerWindowConfig<'a> {
    pub layer: Layer,
    pub keyboard_mode: KeyboardMode,
    pub exclusive_zone: i32,
    pub anchors: &'a [(Edge, bool)],
    pub margin_bottom: i32,
    pub namespace: Option<&'a str>,
}
