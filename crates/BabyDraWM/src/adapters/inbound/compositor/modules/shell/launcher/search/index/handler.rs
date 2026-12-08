use super::super::SearchItem;
use super::models::FileIndex;
use crate::adapters::inbound::compositor::modules::shell::launcher::LauncherApp;
use common::constants::launcher::SEARCH_ROWS_PER_CATEGORY;

pub(super) fn score(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if let Some(position) = haystack.find(needle) {
        return Some(if position == 0 { 0 } else { 10 + position });
    }
    subsequence_score(haystack, needle)
}

fn subsequence_score(haystack: &str, needle: &str) -> Option<usize> {
    let mut wanted = needle.chars();
    let mut current = wanted.next()?;
    let mut previous: Option<usize> = None;
    let mut gaps = 0usize;
    for (index, ch) in haystack.chars().enumerate() {
        if ch != current {
            if previous.is_some() {
                gaps += 1;
            }
            continue;
        }
        previous = Some(index);
        match wanted.next() {
            Some(next) => current = next,
            None => return Some(500 + gaps),
        }
    }
    None
}

pub(crate) fn build_results(
    query: &str,
    apps: &[LauncherApp],
    files: &FileIndex,
) -> Vec<SearchItem> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let needle = query.trim().to_lowercase();

    let mut scored: Vec<(usize, usize)> = apps
        .iter()
        .enumerate()
        .filter_map(|(index, app)| score(&app.name_lower, &needle).map(|value| (value, index)))
        .collect();
    if scored.len() > SEARCH_ROWS_PER_CATEGORY {
        scored.select_nth_unstable_by_key(SEARCH_ROWS_PER_CATEGORY, |entry| *entry);
        scored.truncate(SEARCH_ROWS_PER_CATEGORY);
    }
    scored.sort_by_key(|entry| *entry);

    let mut results: Vec<SearchItem> = scored
        .into_iter()
        .map(|(_, index)| {
            let app = &apps[index];
            SearchItem::app(index, app.name.clone(), app.icon.clone())
        })
        .collect();
    results.extend(files.matches(&needle, SEARCH_ROWS_PER_CATEGORY));
    results.push(SearchItem::web(query.trim()));
    results
}

pub(crate) fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substring_matches_outrank_subsequence_matches() {
        let contiguous = score("firefox", "fire").unwrap();
        let subsequence = score("file manager", "fr").unwrap();
        assert!(contiguous < subsequence);
        assert!(score("notes", "xyz").is_none());
    }

    #[test]
    fn subsequence_score_matches_leftmost_greedy_gaps() {
        assert_eq!(score("file manager", "fr"), Some(510));
        assert_eq!(score("axb", "ab"), Some(501));
        assert_eq!(score("notes", "nts"), Some(502));
    }

    #[test]
    fn web_query_is_escaped() {
        assert_eq!(url_encode("a b&c"), "a%20b%26c");
    }
}
