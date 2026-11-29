
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuActionRef {
    pub bus_name: String,
    pub object_path: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct DbusMenuItem {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub visible: bool,
    pub is_separator: bool,
    pub has_submenu: bool,
    pub toggle_type: Option<String>,
    pub toggle_state: Option<i32>,
    pub children: Vec<DbusMenuItem>,
    pub action: Option<MenuActionRef>,
}
