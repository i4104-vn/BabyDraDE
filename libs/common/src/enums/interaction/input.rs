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
