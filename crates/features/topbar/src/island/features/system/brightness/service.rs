
use services::system::hardware::BacklightReader;

pub fn read() -> f64 {
    let mut reader = BacklightReader::new();
    reader
        .read()
        .map(|info| f64::from(info.percent))
        .unwrap_or(0.0)
}
