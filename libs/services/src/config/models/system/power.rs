
use serde::{Deserialize, Serialize};

fn default_power_profile() -> String {
    "balanced".to_string()
}

fn default_saver_threshold() -> u32 {
    20
}

fn default_charge_limit() -> u32 {
    80
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PowerConfig {
    #[serde(default = "default_power_profile")]
    pub profile: String,
    #[serde(default = "common::default_true")]
    pub auto_saver_enabled: bool,
    #[serde(default = "default_saver_threshold")]
    pub saver_threshold: u32,
    #[serde(default = "default_charge_limit")]
    pub charge_limit: u32,
}

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            profile: default_power_profile(),
            auto_saver_enabled: common::default_true(),
            saver_threshold: default_saver_threshold(),
            charge_limit: default_charge_limit(),
        }
    }
}
