
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_icon_size() -> u32 {
    48
}

fn default_grid_spacing() -> u32 {
    16
}

fn default_desktop_sort_by() -> String {
    "name".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CustomContextItem {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DesktopConfig {
    #[serde(default = "common::default_true")]
    pub show_icons: bool,
    #[serde(default = "default_icon_size")]
    pub icon_size: u32,
    #[serde(default = "default_grid_spacing")]
    pub grid_spacing: u32,
    #[serde(default = "default_desktop_sort_by")]
    pub sort_by: String,
    #[serde(default = "common::default_true")]
    pub auto_arrange: bool,
    #[serde(skip)]
    pub icon_positions: HashMap<String, (i32, i32)>,
    #[serde(default)]
    pub custom_context_items: Vec<CustomContextItem>,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            show_icons: true,
            icon_size: default_icon_size(),
            grid_spacing: default_grid_spacing(),
            sort_by: default_desktop_sort_by(),
            auto_arrange: true,
            icon_positions: HashMap::new(),
            custom_context_items: Vec::new(),
        }
    }
}
