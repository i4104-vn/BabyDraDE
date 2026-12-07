#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuAction {
    pub bus_name: String,
    pub object_path: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MenuItem {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub visible: bool,
    pub is_separator: bool,
    pub has_submenu: bool,
    pub children: Vec<MenuItem>,
    pub action: Option<MenuAction>,
}
