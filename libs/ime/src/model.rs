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
    pub const VIQR: Self = Self("viqr");
    pub const MICROSOFT: Self = Self("microsoft");
    pub const TELEX_2: Self = Self("telex2");
    pub const TELEX_VNI: Self = Self("telex_vni");
    pub const TELEX_W: Self = Self("telex_w");
    pub const TELEX_VNI_VIQR: Self = Self("telex_vni_viqr");
    pub const VNI_FRENCH: Self = Self("vni_french");
    pub const CUSTOM: Self = Self("custom");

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

/// Output encoding applied to committed text and preedit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Charset {
    #[default]
    Unicode,
    Tcvn3,
    VniWindows,
    UnicodeCompound,
    Windows1258,
    Viqr,
    Viscii,
    Vps,
    Bkhcm1,
    Bkhcm2,
    VietwareX,
    VietwareFull,
    Utf8,
    NcrDecimal,
    NcrHex,
    UnicodeCStringHex,
    UnicodeCStringDecimal,
}

impl Charset {
    pub const ALL: [Self; 17] = [
        Self::Unicode,
        Self::Tcvn3,
        Self::VniWindows,
        Self::UnicodeCompound,
        Self::Windows1258,
        Self::Viqr,
        Self::Viscii,
        Self::Vps,
        Self::Bkhcm1,
        Self::Bkhcm2,
        Self::VietwareX,
        Self::VietwareFull,
        Self::Utf8,
        Self::NcrDecimal,
        Self::NcrHex,
        Self::UnicodeCStringHex,
        Self::UnicodeCStringDecimal,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unicode => "unicode",
            Self::Tcvn3 => "tcvn3",
            Self::VniWindows => "vni_windows",
            Self::UnicodeCompound => "unicode_to_hop",
            Self::Windows1258 => "windows_1258",
            Self::Viqr => "viqr",
            Self::Viscii => "viscii",
            Self::Vps => "vps",
            Self::Bkhcm1 => "bkhcm1",
            Self::Bkhcm2 => "bkhcm2",
            Self::VietwareX => "vietware_x",
            Self::VietwareFull => "vietware_full",
            Self::Utf8 => "utf8",
            Self::NcrDecimal => "ncr_decimal",
            Self::NcrHex => "ncr_hex",
            Self::UnicodeCStringHex => "unicode_c_string_hex",
            Self::UnicodeCStringDecimal => "unicode_c_string_decimal",
        }
    }

    /// Human-readable name from the `Output charset` menu.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Unicode => "Unicode",
            Self::Tcvn3 => "TCVN3 (ABC)",
            Self::VniWindows => "VNI Windows",
            Self::UnicodeCompound => "Unicode tổ hợp",
            Self::Windows1258 => "Windows 1258 codepage",
            Self::Viqr => "VIQR",
            Self::Viscii => "VISCII",
            Self::Vps => "VPS",
            Self::Bkhcm1 => "BKHCM 1",
            Self::Bkhcm2 => "BKHCM 2",
            Self::VietwareX => "Vietware X",
            Self::VietwareFull => "Vietware Full",
            Self::Utf8 => "UTF-8",
            Self::NcrDecimal => "NCR Decimal",
            Self::NcrHex => "NCR Hex",
            Self::UnicodeCStringHex => "Unicode C string Hex",
            Self::UnicodeCStringDecimal => "Unicode C string Decimal",
        }
    }
}

impl std::str::FromStr for Charset {
    type Err = ();

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let normalized = raw.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|charset| {
                charset.as_str() == normalized
                    || charset.display_name().to_ascii_lowercase() == normalized
            })
            .ok_or(())
    }
}

impl fmt::Display for Charset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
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
