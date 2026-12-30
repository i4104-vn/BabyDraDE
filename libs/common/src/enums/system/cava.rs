#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CavaMode {
    Undecided,
    Cava,
    Fallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaybackState {
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CavaInputMethod {
    Pulse,
    Pipewire,
    Alsa,
    Fifo,
    Jack,
    PortAudio,
    CoreAudio,
    Sndio,
    Oss,
    Shmem,
}

impl CavaInputMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pulse => "pulse",
            Self::Pipewire => "pipewire",
            Self::Alsa => "alsa",
            Self::Fifo => "fifo",
            Self::Jack => "jack",
            Self::PortAudio => "portaudio",
            Self::CoreAudio => "coreaudio",
            Self::Sndio => "sndio",
            Self::Oss => "oss",
            Self::Shmem => "shmem",
        }
    }
}
