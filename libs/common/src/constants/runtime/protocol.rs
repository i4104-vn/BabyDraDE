use std::time::Duration;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
pub const PROTOCOL_VERSION: u16 = 2;
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
#[cfg(feature = "serde")]
pub(crate) const MAX_FRAME_BYTES: usize = MAX_MESSAGE_BYTES + 1;
pub const PEERS_TOPIC: &str = "bus/peers";
pub const PEER_OFFLINE_TTL: Duration = Duration::from_secs(30);
pub const RETAINED_MESSAGE_TTL: Duration = Duration::from_secs(30);
pub const PEER_OFFLINE_LIMIT: usize = 32;
pub const ROUTER_SOURCE: &str = "router";
pub const CONFIG_RELOAD_TOPIC: &str = "config/reload";
pub const IME_TOPIC: &str = "ime/state";
pub const LOCK_TOPIC: &str = "system/lock";
