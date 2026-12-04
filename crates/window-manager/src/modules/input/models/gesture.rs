#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowIntent {
    Consumed,
    CycleFocus { forward: bool },
    Maximize,
    Minimize,
    Fullscreen,
    Close,
    MiddleClick,
    ShowDesktop,
    OpenLauncher,
    Back,
}
