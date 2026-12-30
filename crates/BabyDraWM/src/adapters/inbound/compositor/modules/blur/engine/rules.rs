use super::super::config;
use super::BlurEngine;
use crate::adapters::inbound::compositor::modules::window::metadata;
use smithay::desktop::Window;
use std::borrow::Cow;
use std::collections::HashMap;
#[cfg(test)]
use tracing::info;

fn rule_eq_lowercase(cached_lower: &str, raw_trimmed: &str) -> bool {
    if cached_lower.is_ascii() && raw_trimmed.is_ascii() {
        cached_lower.eq_ignore_ascii_case(raw_trimmed)
    } else {
        cached_lower == raw_trimmed.to_lowercase()
    }
}

fn normalized_rule<'a>(raw: &'a str) -> Option<Cow<'a, str>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed
        .bytes()
        .all(|b| !b.is_ascii_alphabetic() || b.is_ascii_lowercase())
        && trimmed.is_ascii()
    {
        Some(Cow::Borrowed(trimmed))
    } else {
        Some(Cow::Owned(trimmed.to_lowercase()))
    }
}

fn layer_rule_matches(ns_lower: &str, rule: &str) -> bool {
    rule == "*" || ns_lower == rule || ns_lower.contains(rule)
}

fn target_matches_rule(rule: &str, app_lower: Option<&str>, title_lower: Option<&str>) -> bool {
    if rule == "*" {
        return true;
    }
    if let Some(app) = app_lower {
        if app == rule || app.contains(rule) {
            return true;
        }
    }
    if let Some(title) = title_lower {
        if title == rule || title.contains(rule) {
            return true;
        }
    }
    false
}

impl BlurEngine {
    pub(crate) fn new() -> Self {
        let params = config::load();
        let rules_lower = params
            .app_rules
            .iter()
            .map(|r| r.trim().to_lowercase())
            .filter(|r| !r.is_empty())
            .collect();
        Self {
            params,
            rules_lower,
            pipeline: None,
            pipeline_failed: false,
            backdrops: HashMap::new(),
            expired_ids: Vec::new(),
            evict_candidates: Vec::new(),
            frame: 0,
        }
    }

    pub(crate) fn sync_rules(&mut self) {
        self.rules_lower = self
            .params
            .app_rules
            .iter()
            .map(|r| r.trim().to_lowercase())
            .filter(|r| !r.is_empty())
            .collect();
    }

    fn rules_current(&self) -> bool {
        let mut cached = self.rules_lower.iter();
        let all_match = self
            .params
            .app_rules
            .iter()
            .map(|rule| rule.trim())
            .filter(|rule| !rule.is_empty())
            .all(|rule| cached.next().is_some_and(|c| rule_eq_lowercase(c, rule)));
        all_match && cached.next().is_none()
    }

    pub(crate) fn reload_config(&mut self) {
        self.params = config::load();
        self.sync_rules();
    }

    pub(crate) fn matches_window(&self, window: &Window) -> bool {
        if !self.params.enabled {
            return false;
        }
        match metadata::get(window) {
            Some(info) => self.matches_app_or_title(Some(&info.app_id), Some(&info.title)),
            None => self.matches_app_or_title(None, None),
        }
    }

    pub(crate) fn matches_layer(&self, namespace: &str) -> bool {
        if !self.params.enabled {
            return false;
        }

        let ns_lower = namespace.to_lowercase();
        if ns_lower.contains("topbar")
            || ns_lower.contains("desktop")
            || ns_lower.contains("wallpaper")
            || ns_lower.contains("lock")
        {
            return false;
        }

        if self.rules_current() {
            return self
                .rules_lower
                .iter()
                .any(|rule| layer_rule_matches(&ns_lower, rule));
        }

        self.params
            .app_rules
            .iter()
            .filter_map(|rule| normalized_rule(rule))
            .any(|rule| layer_rule_matches(&ns_lower, &rule))
    }

    pub(crate) fn matches_app_or_title(&self, app_id: Option<&str>, title: Option<&str>) -> bool {
        if self.params.blur_all {
            return true;
        }

        let app_lower = app_id.map(str::to_lowercase);
        let title_lower = title.map(str::to_lowercase);
        let app_ref = app_lower.as_deref();
        let title_ref = title_lower.as_deref();

        if self.rules_current() {
            return self
                .rules_lower
                .iter()
                .any(|rule| target_matches_rule(rule, app_ref, title_ref));
        }

        self.params
            .app_rules
            .iter()
            .filter_map(|rule| normalized_rule(rule))
            .any(|rule| target_matches_rule(&rule, app_ref, title_ref))
    }

    #[cfg(test)]
    pub(crate) fn add_app(&mut self, app_id: &str) {
        let trimmed = app_id.trim();
        if !trimmed.is_empty()
            && !self
                .params
                .app_rules
                .iter()
                .any(|r| r.eq_ignore_ascii_case(trimmed))
        {
            info!("BabyDraDE BlurEngine: adding app rule '{}'", trimmed);
            self.params.app_rules.push(trimmed.to_string());
            self.sync_rules();
            config::save(&self.params);
        }
    }

    #[cfg(test)]
    pub(crate) fn remove_app(&mut self, app_id: &str) {
        let trimmed = app_id.trim();
        if let Some(pos) = self
            .params
            .app_rules
            .iter()
            .position(|r| r.eq_ignore_ascii_case(trimmed))
        {
            info!("BabyDraDE BlurEngine: removing app rule '{}'", trimmed);
            self.params.app_rules.remove(pos);
            self.sync_rules();
            config::save(&self.params);
        }
    }

    #[cfg(test)]
    pub(crate) fn toggle_app(&mut self, app_id: &str) -> bool {
        let trimmed = app_id.trim();
        if self.matches_app_or_title(Some(trimmed), None) {
            self.remove_app(trimmed);
            false
        } else {
            self.add_app(trimmed);
            true
        }
    }

    #[cfg(test)]
    pub(crate) fn set_blur_all(&mut self, mode: common::enums::BlurAllMode) {
        let blur_all = matches!(mode, common::enums::BlurAllMode::AllWindows);
        self.params.blur_all = blur_all;
        config::save(&self.params);
        info!("BabyDraDE BlurEngine: blur_all set to {}", blur_all);
    }
}
