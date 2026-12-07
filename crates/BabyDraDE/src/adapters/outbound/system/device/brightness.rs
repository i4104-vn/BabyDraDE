use services::system::hardware::BacklightReader;

pub fn read() -> f64 {
    BacklightReader::new()
        .read()
        .map(|info| f64::from(info.percent))
        .unwrap_or(80.0)
}

pub fn set(value: f64) {
    let mut reader = BacklightReader::new();
    let _ = reader.set_brightness_percent(value.clamp(1.0, 100.0).round() as u8);
}
