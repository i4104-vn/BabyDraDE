use common::constants::topbar::APP_WINDOWS_POPOVER_GROUP_THRESHOLD;
use common::protocol::ActiveWindowInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AppIdentity {
    pub(super) app_id: String,
    pub(super) process_id: Option<u32>,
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

pub(super) fn is_same_app(first: &ActiveWindowInfo, second: &ActiveWindowInfo) -> bool {
    let (first_id, second_id) = (first.app_id.trim(), second.app_id.trim());
    if !first_id.is_empty() && !second_id.is_empty() {
        return first_id == second_id;
    }
    match (first.process_id, second.process_id) {
        (Some(first_pid), Some(second_pid)) => first_pid == second_pid,
        _ => !first.title.trim().is_empty() && first.title == second.title,
    }
}

pub(super) fn same_app_windows(
    current: &ActiveWindowInfo,
    windows: &[ActiveWindowInfo],
) -> Vec<ActiveWindowInfo> {
    let mut result: Vec<ActiveWindowInfo> = windows
        .iter()
        .filter(|window| is_same_app(current, window))
        .cloned()
        .collect();
    let contains_current = result
        .iter()
        .any(|window| window.app_id == current.app_id && window.title == current.title);
    if !contains_current {
        result.insert(0, current.clone());
    }
    result
}

pub(super) fn truncate_title(title: &str, max_chars: usize) -> String {
    if title.chars().count() <= max_chars {
        return title.to_string();
    }
    let kept: String = title.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{kept}…")
}

pub(super) fn should_group_windows(window_count: usize) -> bool {
    window_count > APP_WINDOWS_POPOVER_GROUP_THRESHOLD
}

pub(super) fn group_windows_by_app(
    windows: &[ActiveWindowInfo],
) -> Vec<(ActiveWindowInfo, Vec<ActiveWindowInfo>)> {
    let mut groups: Vec<(ActiveWindowInfo, Vec<ActiveWindowInfo>)> = Vec::new();
    for window in windows {
        if let Some((_, group_windows)) = groups
            .iter_mut()
            .find(|(representative, _)| is_same_app(representative, window))
        {
            group_windows.push(window.clone());
        } else {
            groups.push((window.clone(), vec![window.clone()]));
        }
    }
    groups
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

    #[test]
    fn same_app_windows_groups_by_app_id() {
        let current = info("code", "main.rs - Code", Some(42));
        let windows = vec![
            info("code", "main.rs - Code", Some(42)),
            info("code", "lib.rs - Code", Some(42)),
            info("firefox", "Inbox - Firefox", Some(7)),
        ];

        assert_eq!(
            same_app_windows(&current, &windows)
                .iter()
                .map(|window| window.title.as_str())
                .collect::<Vec<_>>(),
            vec!["main.rs - Code", "lib.rs - Code"]
        );
    }

    #[test]
    fn same_app_windows_falls_back_to_process_id_without_app_id() {
        let current = info("", "Terminal", Some(9));
        let windows = vec![
            info("", "Terminal", Some(9)),
            info("", "Terminal", Some(10)),
            info("", "Editor", Some(9)),
        ];

        let grouped = same_app_windows(&current, &windows);
        assert_eq!(grouped.len(), 2);
        assert!(grouped.iter().all(|window| window.process_id == Some(9)));
    }

    #[test]
    fn same_app_windows_inserts_current_when_missing_from_the_list() {
        let current = info("code", "new.rs - Code", Some(42));
        let windows = vec![info("code", "main.rs - Code", Some(42))];

        let grouped = same_app_windows(&current, &windows);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0], current);
    }

    #[test]
    fn truncate_title_keeps_short_names_unchanged() {
        assert_eq!(truncate_title("Firefox", 25), "Firefox");
        assert_eq!(truncate_title("", 25), "");
    }

    #[test]
    fn truncate_title_limits_long_names_to_the_max_chars() {
        let truncated = truncate_title("A very long application name here", 25);
        assert_eq!(truncated.chars().count(), 25);
        assert!(truncated.ends_with('…'));

        let exact = "1234567890123456789012345";
        assert_eq!(truncate_title(exact, 25), exact);
    }

    #[test]
    fn truncate_title_counts_characters_not_bytes() {
        let title = "Ứng dụng trình duyệt rất dài ở đây";
        let truncated = truncate_title(title, 25);
        assert_eq!(truncated.chars().count(), 25);
        assert!(truncated.ends_with('…'));
    }

    #[test]
    fn grouping_only_starts_above_ten_windows() {
        assert!(!should_group_windows(0));
        assert!(!should_group_windows(10));
        assert!(should_group_windows(11));
    }

    #[test]
    fn group_windows_by_app_collects_every_window_under_its_app() {
        let windows = vec![
            info("firefox", "Inbox - Firefox", Some(7)),
            info("code", "main.rs - Code", Some(42)),
            info("firefox", "Docs - Firefox", Some(7)),
            info("code", "lib.rs - Code", Some(42)),
            info("terminal", "Terminal", Some(9)),
        ];

        let groups = group_windows_by_app(&windows);

        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].0.app_id, "firefox");
        assert_eq!(
            groups[0]
                .1
                .iter()
                .map(|window| window.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Inbox - Firefox", "Docs - Firefox"]
        );
        assert_eq!(groups[1].0.app_id, "code");
        assert_eq!(groups[1].1.len(), 2);
        assert_eq!(groups[2].0.title, "Terminal");
        assert_eq!(groups[2].1.len(), 1);
    }
}
