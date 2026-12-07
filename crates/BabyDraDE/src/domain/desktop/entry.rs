use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    name: String,
    path: PathBuf,
    icon_name: String,
    is_dir: bool,
}

impl DesktopEntry {
    pub fn try_new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
        icon_name: impl Into<String>,
        is_dir: bool,
    ) -> Option<Self> {
        let name = name.into();
        let trimmed = name.trim();
        let path = path.into();
        if trimmed.is_empty() || path.as_os_str().is_empty() {
            return None;
        }
        let icon = icon_name.into();
        let icon_name = if icon.trim().is_empty() {
            if is_dir {
                "folder".to_string()
            } else {
                "text-x-generic".to_string()
            }
        } else {
            icon
        };
        Some(Self {
            name: trimmed.to_string(),
            path,
            icon_name,
            is_dir,
        })
    }

    pub fn new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
        icon_name: impl Into<String>,
        is_dir: bool,
    ) -> Self {
        let name = name.into();
        let path = path.into();
        let icon_name = icon_name.into();
        Self::try_new(name.clone(), path.clone(), icon_name.clone(), is_dir).unwrap_or(Self {
            name,
            path,
            icon_name,
            is_dir,
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_new_rejects_blank_name_or_empty_path() {
        assert!(DesktopEntry::try_new("   ", "/tmp/a", "folder", true).is_none());
        assert!(DesktopEntry::try_new("Docs", "", "folder", true).is_none());
    }

    #[test]
    fn try_new_falls_back_when_icon_name_is_blank() {
        let dir = DesktopEntry::try_new("Docs", "/tmp/docs", "", true).expect("valid dir");
        assert_eq!(dir.icon_name(), "folder");
    }
}
