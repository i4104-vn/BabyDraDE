use cache::resolve_window_identity;
use catalogue::{clean_app_id, installed_apps};
use process::process_executable_hints;
use resolve::find_by_id;

pub(crate) mod cache;
pub(crate) mod catalogue;
pub(crate) mod process;
pub(crate) mod resolve;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct WindowContext {
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) process_id: Option<u32>,
}

impl WindowContext {
    pub(crate) fn new(app_id: &str, title: &str, process_id: Option<u32>) -> Self {
        Self {
            app_id: app_id.to_string(),
            title: title.to_string(),
            process_id,
        }
    }
}

pub fn get_title_app_part(title: &str) -> Option<String> {
    let normalised = title.replace(['—', '–'], "-");
    normalised
        .rsplit_once(" - ")
        .map(|(_, part)| part.trim().to_string())
        .filter(|part| !part.is_empty())
}

pub fn is_shared_app_id(app_id: &str) -> bool {
    let id = clean_app_id(app_id);
    id.is_empty() || find_by_id(installed_apps().as_slice(), id).is_none()
}

pub fn get_process_app_name(process_id: u32) -> Option<String> {
    process_executable_hints(process_id).into_iter().next()
}

pub fn get_window_app_candidates(
    app_id: &str,
    title: &str,
    process_id: Option<u32>,
) -> Vec<String> {
    resolve_window_identity(WindowContext::new(app_id, title, process_id)).candidates
}

pub fn get_window_icon_id(app_id: &str, title: &str, process_id: Option<u32>) -> String {
    get_window_app_candidates(app_id, title, process_id)
        .first()
        .cloned()
        .unwrap_or_else(|| clean_app_id(app_id).to_string())
}

pub fn get_window_desktop_entry_id(
    app_id: &str,
    title: &str,
    process_id: Option<u32>,
) -> Option<String> {
    resolve_window_identity(WindowContext::new(app_id, title, process_id)).desktop_entry_id
}

pub fn get_app_display_name(app_id: &str, title: &str) -> String {
    get_app_display_name_with_pid(app_id, title, None)
}

pub fn get_app_display_name_with_pid(app_id: &str, title: &str, process_id: Option<u32>) -> String {
    resolve_window_identity(WindowContext::new(app_id, title, process_id)).name
}
