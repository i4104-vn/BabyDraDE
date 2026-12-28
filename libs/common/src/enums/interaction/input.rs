#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaretUnit {
    Character,
    Word,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaretSelection {
    Move,
    Extend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchEdge {
    Right,
    Bottom,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowPlacementMode {
    Floating,
    Maximized,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitcherDirection {
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileEntryKind {
    File,
    Directory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BluetoothPowerState {
    Enabled,
    Disabled,
}
