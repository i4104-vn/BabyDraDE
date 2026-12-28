#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordKey {
    Control,
    Shift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchCategory {
    Apps,
    Files,
    Web,
}

#[derive(Debug, Clone)]
pub enum SearchAction {
    App(usize),
    Path(std::path::PathBuf),
    Web(String),
}
