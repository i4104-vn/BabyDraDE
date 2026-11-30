use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EngineId(&'static str);

impl EngineId {
    pub const EN: Self = Self("en");
    pub const VI: Self = Self("vi");

    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for EngineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MethodId(&'static str);

impl MethodId {
    pub const TELEX: Self = Self("telex");
    pub const VNI: Self = Self("vni");

    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    pub const fn engine_id(self) -> EngineId {
        EngineId::new(self.0)
    }
}

impl fmt::Display for MethodId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyState {
    Press,
    Release,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const SHIFT: Self = Self(1 << 0);
    pub const CONTROL: Self = Self(1 << 1);
    pub const ALT: Self = Self(1 << 2);
    pub const SUPER: Self = Self(1 << 3);

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub sym: u32,
    pub state: KeyState,
    pub modifiers: Modifiers,
}

impl KeyEvent {
    pub const fn pressed(sym: u32) -> Self {
        Self {
            sym,
            state: KeyState::Press,
            modifiers: Modifiers(0),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EngineUpdate {
    /// Text currently being composed. An empty string clears the client preedit.
    pub preedit: Option<String>,
    pub commit: Option<String>,
    pub delete_before: u32,
    pub forward: bool,
}

impl EngineUpdate {
    pub fn forward() -> Self {
        Self {
            forward: true,
            ..Self::default()
        }
    }

    pub fn commit(text: String) -> Self {
        Self {
            commit: Some(text),
            ..Self::default()
        }
    }
}
