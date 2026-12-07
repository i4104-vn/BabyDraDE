use services::system::ActiveWindowInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AppIdentity {
    app_id: String,
    process_id: Option<u32>,
}

pub(super) fn app_identity(info: &ActiveWindowInfo) -> AppIdentity {
    AppIdentity {
        app_id: info.app_id.clone(),
        process_id: info.process_id,
    }
}

pub(super) fn has_stable_identity(info: &ActiveWindowInfo) -> bool {
    !info.app_id.trim().is_empty() || info.process_id.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(app_id: &str, title: &str, process_id: Option<u32>) -> ActiveWindowInfo {
        ActiveWindowInfo {
            app_id: app_id.to_string(),
            title: title.to_string(),
            process_id,
        }
    }

    #[test]
    fn title_change_keeps_the_same_app_identity() {
        let first = info("firefox", "notes.md - Firefox", Some(42));
        let renamed = info("firefox", "other.md - Firefox", Some(42));
        assert_eq!(app_identity(&first), app_identity(&renamed));

        let other_pid = info("firefox", "notes.md - Firefox", Some(43));
        let other_app = info("chromium", "notes.md - Firefox", Some(42));
        assert_ne!(app_identity(&first), app_identity(&other_pid));
        assert_ne!(app_identity(&first), app_identity(&other_app));
    }

    #[test]
    fn stable_identity_does_not_depend_on_the_title() {
        assert!(has_stable_identity(&info("firefox", "", None)));
        assert!(has_stable_identity(&info("", "", Some(42))));
        assert!(!has_stable_identity(&info("", "Firefox", None)));
    }
}
