#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrayItem {
    pub service: String,
    pub path: String,
    pub icon_name: String,
    pub title: String,
    pub status: String,
    pub item_is_menu: bool,
    pub menu_path: String,
}
