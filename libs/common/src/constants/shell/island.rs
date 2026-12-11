use std::time::Duration;

pub const CAPSULE_WIDTH: i32 = 180;
pub const PLAYER_CAPSULE_WIDTH: i32 = 200;
pub const WELCOME_CAPSULE_WIDTH: i32 = 230;
pub const CAPSULE_HEIGHT: i32 = 30;
pub const CAPSULE_MIN_HEIGHT: i32 = 22;

pub const WELCOME_PRIORITY: u32 = 100;
pub const POWER_PRIORITY: u32 = 100;
pub const IME_PRIORITY: u32 = 96;
pub const CLIPBOARD_PRIORITY: u32 = 95;
pub const VOLUME_PRIORITY: u32 = 95;
pub const BRIGHTNESS_PRIORITY: u32 = 95;
pub const BATTERY_PRIORITY: u32 = 94;
pub const NETWORK_PRIORITY: u32 = 92;
pub const BLUETOOTH_PRIORITY: u32 = 92;
pub const RECORDING_PRIORITY: u32 = 85;
pub const MEDIA_PRIORITY: u32 = 50;
pub const DEFAULT_PRIORITY: u32 = 50;

pub const WELCOME_DISPLAY_DURATION: Duration = Duration::from_secs(5);
pub const POWER_POPUP_DURATION: Duration = Duration::from_secs(30);
pub const POWER_CLOSE_GRACE: Duration = Duration::from_secs(2);
pub const CLIPBOARD_POPUP_DURATION: Duration = Duration::from_secs(15);
pub const CLIPBOARD_CLOSE_GRACE: Duration = Duration::from_secs(2);
pub const CLIPBOARD_ENABLED_CHECK_INTERVAL: Duration = Duration::from_secs(2);
pub const CLIPBOARD_MAX_VISIBLE_ITEMS: usize = 10;
pub const CLIPBOARD_REVISION_TTL: Duration = Duration::from_millis(500);
pub const CLIPBOARD_REVISION_HASH_OFFSET: u64 = 14_695_981_039_346_656_037;
pub const CLIPBOARD_REVISION_HASH_PRIME: u64 = 1_099_511_628_211;
pub const RECORDING_POPUP_DURATION: Duration = Duration::from_secs(30);

pub const MEDIA_POLL_INTERVAL: Duration = Duration::from_secs(1);
pub const RECORDING_POLL_INTERVAL: Duration = Duration::from_millis(500);
pub const BATTERY_POLL_INTERVAL: Duration = Duration::from_secs(1);
pub const BATTERY_SHOW_DURATION: Duration = Duration::from_secs(5);
pub const NETWORK_POLL_INTERVAL: Duration = Duration::from_millis(800);
pub const NETWORK_SHOW_DURATION: Duration = Duration::from_millis(2000);
pub const BLUETOOTH_POLL_INTERVAL: Duration = Duration::from_secs(1);
pub const BLUETOOTH_SHOW_DURATION: Duration = Duration::from_millis(2000);
pub const BLUETOOTH_COMMAND_TIMEOUT: Duration = Duration::from_secs(2);
pub const BLUETOOTH_COMMAND_POLL_INTERVAL: Duration = Duration::from_millis(10);
pub const IME_SHOW_DURATION: Duration = Duration::from_secs(2);
pub const IME_ICON: &str = "keyboard";
pub const BRIGHTNESS_POLL_INTERVAL: Duration = Duration::from_millis(500);
pub const BRIGHTNESS_SHOW_DURATION: Duration = Duration::from_millis(1500);
pub const VOLUME_POLL_INTERVAL: Duration = Duration::from_millis(500);
pub const VOLUME_SHOW_DURATION: Duration = Duration::from_millis(1500);

pub const LOW_BATTERY_PERCENTAGE: u8 = 20;
pub const VOLUME_CHANGE_THRESHOLD: f64 = 0.5;
pub const BRIGHTNESS_CHANGE_THRESHOLD: f64 = 0.5;
pub const WIFI_STRENGTH_MIN_DBM: i32 = -90;
pub const WIFI_STRENGTH_RANGE_DBM: i32 = 60;

pub const PLAYERCTL_METADATA_FORMAT: &str = "{{ status }}|//|{{ title }}|//|{{ artist }}|//|{{ playerName }}|//|{{ mpris:artUrl }}|//|{{ position }}|//|{{ mpris:length }}";
pub const IME_METHODS: [(&str, &str); 9] = [
    ("telex", "Telex"),
    ("vni", "VNI"),
    ("viqr", "VIQR"),
    ("microsoft", "Microsoft layout"),
    ("telex2", "Telex 2"),
    ("telex_w", "Telex W"),
    ("telex_vni", "Telex + VNI"),
    ("telex_vni_viqr", "Telex + VNI + VIQR"),
    ("vni_french", "VNI Bàn phím tiếng Pháp"),
];
pub const IME_CHARSETS: [(&str, &str); 17] = [
    ("unicode", "Unicode"),
    ("tcvn3", "TCVN3 (ABC)"),
    ("vni_windows", "VNI Windows"),
    ("unicode_to_hop", "Unicode tổ hợp"),
    ("windows_1258", "Windows 1258 codepage"),
    ("viqr", "VIQR"),
    ("viscii", "VISCII"),
    ("vps", "VPS"),
    ("bkhcm1", "BKHCM 1"),
    ("bkhcm2", "BKHCM 2"),
    ("vietware_x", "Vietware X"),
    ("vietware_full", "Vietware Full"),
    ("utf8", "UTF-8"),
    ("ncr_decimal", "NCR Decimal"),
    ("ncr_hex", "NCR Hex"),
    ("unicode_c_string_hex", "Unicode C string Hex"),
    ("unicode_c_string_decimal", "Unicode C string Decimal"),
];
pub const ISLAND_CLIPBOARD_TOPIC: &str = "clipboard";
pub const ISLAND_POWER_TOPIC: &str = "power";
pub const ISLAND_RECORDING_TOPIC: &str = "recording";
pub const ISLAND_METHOD_SHOW_CLIPBOARD: &str = "ShowClipboard";
pub const ISLAND_METHOD_TOGGLE_CLIPBOARD: &str = "ToggleClipboard";
pub const ISLAND_METHOD_SHOW_POWER: &str = "ShowPower";
pub const ISLAND_METHOD_TOGGLE_POWER: &str = "TogglePower";
pub const ISLAND_METHOD_SHOW_RECORDING: &str = "ShowRecording";
pub const ISLAND_INTROSPECTION_XML: &str = r#"
<node>
  <interface name='org.babydra.Island'>
    <method name='ShowClipboard'/>
    <method name='ToggleClipboard'/>
    <method name='ShowPower'/>
    <method name='TogglePower'/>
    <method name='ShowRecording'/>
  </interface>
</node>"#;
pub const ISLAND_SHORTCUTS: [(&str, &str, &str); 3] = [
    ("clipboard", "W-v", "ToggleClipboard"),
    ("recording", "W-r", "ShowRecording"),
    ("power", "W-F4", "TogglePower"),
];
