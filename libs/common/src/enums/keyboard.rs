#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KeyboardAction {
    QuitCompositor,
    CloseActiveWindow,
    LockScreen,
    ReloadConfig,
    ToggleLauncher,
    Screenshot,
<<<<<<< HEAD
=======
    ToggleSettings,
>>>>>>> refs/remotes/origin/main
    ToggleMaximize,
    Minimize,
    ToggleFullscreen,
    CycleWindowFocus { forward: bool },
    AltTabStep { backwards: bool },
    AltTabCancel,
    AltTabCommit,
}
