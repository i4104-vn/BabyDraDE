use super::super::SearchItem;
use super::handler::score;
use services::files::index::{scan_home, FileEntry, MAX_DEPTH, MAX_ENTRIES, SKIP_DIRS};

pub(crate) struct FileIndex {
    entries: Vec<FileEntry>,
}

impl Default for FileIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl FileIndex {
    pub(crate) fn new() -> Self {
        Self {
            entries: scan_home(MAX_ENTRIES, MAX_DEPTH, SKIP_DIRS),
        }
    }

    pub(crate) fn matches(&self, query: &str, limit: usize) -> Vec<SearchItem> {
        let mut scored: Vec<(usize, &FileEntry)> = self
            .entries
            .iter()
            .filter_map(|entry| score(&entry.lower, query).map(|score| (score, entry)))
            .collect();
        if scored.len() > limit {
            scored.select_nth_unstable_by(
                limit,
                |(a, left): &(usize, &FileEntry), (b, right): &(usize, &FileEntry)| {
                    a.cmp(b).then_with(|| left.lower.cmp(&right.lower))
                },
            );
            scored.truncate(limit);
        }
        scored.sort_by(|(a, left), (b, right)| a.cmp(b).then_with(|| left.lower.cmp(&right.lower)));
        scored
            .into_iter()
            .map(|(_, entry)| {
                let kind = if entry.is_dir {
                    common::enums::FileEntryKind::Directory
                } else {
                    common::enums::FileEntryKind::File
                };
                SearchItem::file(entry.path.clone(), entry.name.clone(), kind)
            })
            .collect()
    }

    #[cfg(test)]
    fn from_entries(entries: Vec<FileEntry>) -> Self {
        Self { entries }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(name: &str) -> FileEntry {
        FileEntry {
            lower: name.to_lowercase(),
            name: name.to_string(),
            path: PathBuf::from(name),
            is_dir: false,
        }
    }

    #[test]
    fn should_rank_contiguous_matches_then_alphabetical_ties_and_respect_limit() {
        let index = FileIndex::from_entries(vec![
            entry("zebra.txt"),
            entry("Alps"),
            entry("a-long-log.txt"),
            entry("album"),
        ]);

        let items = index.matches("al", 2);
        let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();

        assert_eq!(labels, ["album", "Alps"]);
    }
}
