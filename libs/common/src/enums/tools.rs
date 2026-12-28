#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChooserAction {
    OpenPicked,
    PrintPaths,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsIconKind {
    Wifi,
    Bluetooth,
    Shield,
    Gear,
    Document,
    Monitor,
    WallpaperOrb,
    Battery,
    Grid,
    InfoCircle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPackageAction {
    Uninstall,
    Downgrade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfile {
    PowerSaver,
    Balanced,
    HighPerformance,
}
