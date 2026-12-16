use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CavaError {
    Unavailable,
    InvalidBars(usize),
    InvalidFramerate(u32),
    InvalidAsciiMaxRange(u32),
    InvalidDelimiters { bar: u8, frame: u8 },
    InvalidInputSource(String),
    Io(String),
}

impl fmt::Display for CavaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("cava program is not available"),
            Self::InvalidBars(bars) => write!(f, "invalid cava bar count: {bars}"),
            Self::InvalidFramerate(framerate) => {
                write!(f, "invalid cava framerate: {framerate}")
            }
            Self::InvalidAsciiMaxRange(range) => {
                write!(f, "invalid cava ascii max range: {range}")
            }
            Self::InvalidDelimiters { bar, frame } => {
                write!(f, "invalid cava delimiters: bar={bar} frame={frame}")
            }
            Self::InvalidInputSource(source) => {
                write!(f, "invalid cava input source: {source:?}")
            }
            Self::Io(message) => write!(f, "cava I/O error: {message}"),
        }
    }
}

impl std::error::Error for CavaError {}

impl From<io::Error> for CavaError {
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::NotFound {
            Self::Unavailable
        } else {
            Self::Io(error.to_string())
        }
    }
}
