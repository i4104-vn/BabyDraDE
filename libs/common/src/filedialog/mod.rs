
use std::path::{Path, PathBuf};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum FileDialogMode {
    #[default]
    OpenFile,
    OpenMultipleFiles,
    OpenFolder,
    SaveFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FileFilter {
    pub name: String,
    pub patterns: Vec<String>,
    pub mime_types: Vec<String>,
}

impl FileFilter {
    pub fn all_files() -> Self {
        Self {
            name: "All Files (*.*)".to_string(),
            patterns: vec!["*.*".to_string(), "*".to_string()],
            mime_types: Vec::new(),
        }
    }

    pub fn new(name: impl Into<String>, patterns: &[&str]) -> Self {
        Self {
            name: name.into(),
            patterns: patterns.iter().map(|pattern| pattern.to_string()).collect(),
            mime_types: Vec::new(),
        }
    }

    pub fn parse(spec: &str) -> Option<Self> {
        let (name, patterns) = spec.split_once(':')?;
        let patterns: Vec<String> = patterns
            .split(',')
            .map(|part| part.trim().to_string())
            .collect();
        if name.trim().is_empty() || patterns.iter().all(|pattern| pattern.is_empty()) {
            return None;
        }
        Some(Self::new(
            name.trim(),
            &patterns.iter().map(String::as_str).collect::<Vec<_>>(),
        ))
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FileDialogOptions {
    pub title: String,
    pub mode: FileDialogMode,
    pub initial_folder: Option<PathBuf>,
    pub initial_file: Option<String>,
    pub accept_label: Option<String>,
    pub filters: Vec<FileFilter>,
    pub default_filter_index: Option<usize>,
    pub show_hidden: bool,
}

impl Default for FileDialogOptions {
    fn default() -> Self {
        Self {
            title: "Open File".to_string(),
            mode: FileDialogMode::OpenFile,
            initial_folder: None,
            initial_file: None,
            accept_label: None,
            filters: vec![FileFilter::all_files()],
            default_filter_index: Some(0),
            show_hidden: false,
        }
    }
}

impl FileDialogOptions {
    pub fn open_folder(initial_folder: Option<PathBuf>) -> Self {
        Self {
            title: "Open Folder".to_string(),
            mode: FileDialogMode::OpenFolder,
            initial_folder,
            accept_label: Some("Select".to_string()),
            filters: Vec::new(),
            default_filter_index: None,
            ..Self::default()
        }
    }

    pub fn open_file(initial_folder: Option<PathBuf>, initial_file: Option<String>) -> Self {
        Self {
            title: "Open File".to_string(),
            mode: FileDialogMode::OpenFile,
            initial_folder,
            initial_file,
            accept_label: Some("Open".to_string()),
            ..Self::default()
        }
    }

    pub fn open_multiple(initial_folder: Option<PathBuf>) -> Self {
        Self {
            title: "Open Files".to_string(),
            mode: FileDialogMode::OpenMultipleFiles,
            initial_folder,
            accept_label: Some("Open".to_string()),
            ..Self::default()
        }
    }

    pub fn save_file(initial_folder: Option<PathBuf>, initial_name: Option<String>) -> Self {
        Self {
            title: "Save File".to_string(),
            mode: FileDialogMode::SaveFile,
            initial_folder,
            initial_file: initial_name,
            accept_label: Some("Save".to_string()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FileDialogResult {
    pub cancelled: bool,
    pub paths: Vec<PathBuf>,
}

impl FileDialogResult {
    pub fn success(paths: Vec<PathBuf>) -> Self {
        Self {
            cancelled: false,
            paths,
        }
    }

    pub fn cancel() -> Self {
        Self {
            cancelled: true,
            paths: Vec::new(),
        }
    }

    pub fn single_path(&self) -> Option<&Path> {
        if self.cancelled {
            None
        } else {
            self.paths.first().map(PathBuf::as_path)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct QuickAccessPlace {
    pub name: String,
    pub path: PathBuf,
    pub icon_name: String,
}
