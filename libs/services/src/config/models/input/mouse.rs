use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct MouseConfig {
    #[serde(default)]
    pub natural_scroll: bool,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    pub middle_emulation: bool,
}
