use services::system::media;

pub fn control(command: &str) {
    media::control(command);
}

pub fn metadata() -> Option<String> {
    media::metadata()
}

pub fn artwork(url: &str) -> Option<Vec<u8>> {
    media::artwork(url)
}
