
use std::path::PathBuf;

use gtk4::gdk_pixbuf::Pixbuf;

pub(crate) use state::SearchState;
pub(crate) use text::SearchText;

pub(crate) type SearchRegion = (i32, i32, i32, i32);
pub(crate) type SearchPanelKey = (
    String,
    usize,
    Option<(usize, usize)>,
    usize,
    u64,
    u64,
    SearchRegion,
);
pub(crate) type SearchBackdropKey = ((i32, i32), u64, u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SearchCategory {
    Apps,
    Files,
    Web,
}

impl SearchCategory {
    pub(crate) fn title(self) -> String {
        match self {
            Self::Apps => services::i18n::trans("launcher.apps"),
            Self::Files => services::i18n::trans("launcher.files_dirs"),
            Self::Web => services::i18n::trans("launcher.web_search"),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum SearchAction {
    App(usize),
    Path(PathBuf),
    Web(String),
}

#[derive(Clone, Debug)]
pub(crate) struct SearchItem {
    pub(crate) category: SearchCategory,
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) icon: Option<Pixbuf>,
    pub(crate) is_dir: bool,
    pub(crate) action: SearchAction,
}

impl SearchItem {
    pub(crate) fn app(index: usize, name: String, icon: Option<Pixbuf>) -> Self {
        Self {
            category: SearchCategory::Apps,
            detail: services::i18n::trans("launcher.apps"),
            icon,
            is_dir: false,
            label: name,
            action: SearchAction::App(index),
        }
    }

    pub(crate) fn file(path: PathBuf, name: String, is_dir: bool) -> Self {
        let detail = path
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            category: SearchCategory::Files,
            detail,
            icon: None,
            is_dir,
            label: name,
            action: SearchAction::Path(path),
        }
    }

    pub(crate) fn web(query: &str) -> Self {
        Self {
            category: SearchCategory::Web,
            detail: services::i18n::trans("launcher.web_desc"),
            icon: None,
            is_dir: false,
            label: services::i18n::trans("launcher.google_search").replace("{}", query),
            action: SearchAction::Web(query.to_string()),
        }
    }
}

pub(crate) mod buffer;

pub(crate) mod draw;

pub(crate) mod index;

pub(crate) mod layout;

pub(crate) mod state;

pub(crate) mod text;
