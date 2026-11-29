use std::time::{Duration, Instant};

use crate::system::window::active::{fallback_probe_due, parse_wlrctl_line};
use crate::system::window::get_title_app_part;
use crate::system::window::identity::cache::IdentityCache;
use crate::system::window::identity::catalogue::AppEntry;
use crate::system::window::identity::process::app_name_from_cmdline_bytes;
use crate::system::window::identity::resolve::{
    entry_for_executable_hints, find_by_executable, resolve_identity, WindowIdentity,
};
use crate::system::window::identity::WindowContext;
use crate::system::window::refresh_due;

fn entry(id: &str, name: &str, executable: &str, visible: bool) -> AppEntry {
    AppEntry {
        id: id.to_string(),
        name: name.to_string(),
        executable: executable.to_string(),
        visible,
    }
}

fn catalog() -> Vec<AppEntry> {
    vec![
        entry("alpha-shell", "Alpha Shell", "/usr/bin/alpha-shell", true),
        entry("beta", "Beta Editor", "/usr/bin/beta", true),
        entry("chromium", "Chromium", "/usr/bin/chromium", true),
        entry(
            "antigravity-ide",
            "Antigravity IDE",
            "/usr/bin/antigravity-ide",
            true,
        ),
        entry(
            "antigravity-ide-url-handler",
            "Antigravity IDE - URL Handler",
            "/usr/bin/antigravity-ide",
            false,
        ),
        entry("odd-casing", "bEtA   editor!", "/usr/bin/odd-casing", true),
    ]
}

#[test]
fn process_entry_beats_title_and_app_id() {
    let context = WindowContext::new("chromium", "main.rs - Chromium Browser", None);
    let identity = resolve_identity(&catalog(), &context, Some("/opt/beta/beta"));
    assert_eq!(identity.name, "Beta Editor");
    assert_eq!(
        identity.candidates.first().map(String::as_str),
        Some("beta")
    );
    assert_eq!(identity.desktop_entry_id.as_deref(), Some("beta"));
}

#[test]
fn title_cannot_override_a_matching_process_entry() {
    let context = WindowContext::new("chromium", "Some page - Chromium", None);
    let identity = resolve_identity(&catalog(), &context, Some("/usr/bin/antigravity-ide"));
    assert_eq!(identity.name, "Antigravity IDE");
}

#[test]
fn url_handler_suffix_is_never_injected() {
    let context = WindowContext::new("antigravity-ide", "notes.md - URL Handler", None);
    let identity = resolve_identity(
        &catalog(),
        &context,
        Some("/opt/antigravity-ide/antigravity-ide"),
    );
    assert_eq!(identity.name, "Antigravity IDE");
    assert!(!identity.name.contains("URL Handler"));
    assert_eq!(
        identity.desktop_entry_id.as_deref(),
        Some("antigravity-ide")
    );
}

#[test]
fn exact_installed_name_is_preserved_verbatim() {
    let context = WindowContext::new("", "", None);
    let identity = resolve_identity(&catalog(), &context, Some("/usr/bin/odd-casing"));
    assert_eq!(identity.name, "bEtA   editor!");
}

#[test]
fn app_id_fallback_uses_exact_entry_name() {
    let context = WindowContext::new("beta.desktop", "untitled", None);
    let identity = resolve_identity(&catalog(), &context, None);
    assert_eq!(identity.name, "Beta Editor");
}

#[test]
fn title_fallback_only_matches_the_whole_title() {
    let apps = catalog();
    assert_eq!(
        resolve_identity(&apps, &WindowContext::new("", "Beta Editor", None), None).name,
        "Beta Editor"
    );
    assert_eq!(
        resolve_identity(
            &apps,
            &WindowContext::new("", "main.rs - Beta Editor", None),
            None
        )
        .name,
        "main.rs - Beta Editor"
    );
}

#[test]
fn unknown_app_keeps_raw_id_without_capitalising() {
    let context = WindowContext::new("org.example.gamma", "user@host: ~", None);
    let identity = resolve_identity(&catalog(), &context, None);
    assert_eq!(identity.name, "org.example.gamma");
}

#[test]
fn empty_id_uses_raw_title() {
    let context = WindowContext::new("", "Some Raw Title", None);
    let identity = resolve_identity(&catalog(), &context, None);
    assert_eq!(identity.name, "Some Raw Title");
    assert_eq!(identity.desktop_entry_id, None);
}

#[test]
fn title_part_helper_remains_available() {
    assert_eq!(
        get_title_app_part("a — b - Beta Editor").as_deref(),
        Some("Beta Editor")
    );
    assert_eq!(get_title_app_part("no separator here"), None);
}

#[test]
fn executable_match_uses_basename() {
    assert_eq!(
        find_by_executable(&catalog(), "/usr/bin/beta", "").map(|entry| entry.name),
        Some("Beta Editor".to_string())
    );
}

#[test]
fn shared_executable_prefers_window_id_and_visible_entry() {
    let apps = catalog();
    let entry = find_by_executable(
        &apps,
        "/opt/antigravity-ide/antigravity-ide",
        "antigravity-ide",
    )
    .expect("entry");
    assert_eq!(entry.id, "antigravity-ide");
    assert_eq!(entry.name, "Antigravity IDE");
}

#[test]
fn executable_hints_skip_proc_self_exe_alias() {
    let hints = vec!["exe".to_string(), "antigravity-ide".to_string()];
    assert_eq!(
        entry_for_executable_hints(&catalog(), &hints, "antigravity-ide").map(|entry| entry.id),
        Some("antigravity-ide".to_string())
    );
}

#[test]
fn identity_cache_serves_fresh_hits_and_expires() {
    let now = Instant::now();
    let ttl = Duration::from_secs(2);
    let key = WindowContext::new("beta", "doc", Some(42));
    let context = WindowContext::new("beta", "doc", None);
    let identity = resolve_identity(&catalog(), &context, None);
    let mut cache = IdentityCache::default();
    assert_eq!(cache.get(&key, now, ttl), None);
    cache.insert(key.clone(), identity.clone(), now, ttl, 2);
    assert_eq!(cache.get(&key, now, ttl), Some(identity.clone()));
    assert_eq!(cache.get(&key, now + ttl, ttl), None);
}

#[test]
fn identity_cache_is_bounded() {
    let now = Instant::now();
    let ttl = Duration::from_secs(2);
    let mut cache = IdentityCache::default();
    for pid in 1..=4u32 {
        let key = WindowContext::new("", "", Some(pid));
        cache.insert(
            key,
            WindowIdentity {
                name: String::new(),
                candidates: Vec::new(),
                desktop_entry_id: None,
            },
            now,
            ttl,
            2,
        );
    }
    assert_eq!(cache.entries.len(), 2);
}

#[test]
fn cmdline_parser_extracts_executable_basename() {
    assert_eq!(
        app_name_from_cmdline_bytes(b"/usr/bin/beta\0--new-window\0").as_deref(),
        Some("beta")
    );
    assert_eq!(app_name_from_cmdline_bytes(b"\0").as_deref(), None);
    assert_eq!(app_name_from_cmdline_bytes(b"").as_deref(), None);
}

#[test]
fn fallback_throttle_waits_between_probes() {
    let now = Instant::now();
    let interval = Duration::from_secs(1);
    assert!(refresh_due(None, now, interval));
    assert!(!refresh_due(Some(now), now + interval / 2, interval));
    assert!(refresh_due(Some(now), now + interval, interval));
    assert!(!refresh_due(Some(now + interval), now, interval));
}

#[test]
fn fallback_probe_never_duplicates_work() {
    let now = Instant::now();
    assert!(fallback_probe_due(false, false, false, None, now));
    assert!(!fallback_probe_due(true, false, false, None, now));
    assert!(!fallback_probe_due(false, true, false, None, now));
    assert!(!fallback_probe_due(
        false,
        false,
        false,
        Some(now),
        now + Duration::from_millis(999)
    ));
    assert!(fallback_probe_due(
        false,
        false,
        false,
        Some(now),
        now + Duration::from_secs(1)
    ));
    assert!(!fallback_probe_due(
        false,
        false,
        true,
        Some(now),
        now + Duration::from_secs(1)
    ));
    assert!(fallback_probe_due(
        false,
        false,
        true,
        Some(now),
        now + Duration::from_secs(30)
    ));
}

#[test]
fn catalogue_refresh_uses_its_ttl() {
    let now = Instant::now();
    let ttl = Duration::from_secs(30);
    assert!(refresh_due(None, now, ttl));
    assert!(!refresh_due(Some(now), now + ttl / 2, ttl));
    assert!(refresh_due(Some(now), now + ttl, ttl));
}

#[test]
fn wlrctl_line_parser_keeps_app_id_and_title() {
    let info = parse_wlrctl_line("firefox: Room - Firefox\n").expect("focused window");
    assert_eq!(info.app_id, "firefox");
    assert_eq!(info.title, "Room - Firefox");
    assert_eq!(info.process_id, None);
    assert_eq!(parse_wlrctl_line("  :  \n"), None);
    assert_eq!(parse_wlrctl_line("no separator\n"), None);
}
