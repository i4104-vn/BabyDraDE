use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    name: String,
    path: PathBuf,
    icon_name: String,
    is_dir: bool,
}

impl DesktopEntry {
    pub fn new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
        icon_name: impl Into<String>,
        is_dir: bool,
    ) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            icon_name: icon_name.into(),
            is_dir,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn icon_name(&self) -> &str {
        &self.icon_name
    }

    pub fn is_dir(&self) -> bool {
        self.is_dir
    }
}
