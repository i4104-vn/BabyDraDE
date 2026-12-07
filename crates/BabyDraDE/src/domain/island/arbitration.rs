use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewCandidate {
    pub popover_open: bool,
    pub priority: u32,
    pub request_seq: u64,
    pub index: usize,
}

fn compare_candidates(a: &ViewCandidate, b: &ViewCandidate) -> Ordering {
    b.popover_open
        .cmp(&a.popover_open)
        .then_with(|| b.priority.cmp(&a.priority))
        .then_with(|| a.request_seq.cmp(&b.request_seq))
        .then_with(|| a.index.cmp(&b.index))
}

pub fn ordered_indices(mut candidates: Vec<ViewCandidate>) -> Vec<usize> {
    candidates.sort_by(compare_candidates);
    candidates
        .into_iter()
        .map(|candidate| candidate.index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(
        popover_open: bool,
        priority: u32,
        request_seq: u64,
        index: usize,
    ) -> ViewCandidate {
        ViewCandidate {
            popover_open,
            priority,
            request_seq,
            index,
        }
    }

    #[test]
    fn higher_priority_comes_first() {
        let ordered = ordered_indices(vec![candidate(false, 50, 0, 0), candidate(false, 95, 5, 1)]);

        assert_eq!(ordered, vec![1, 0]);
    }

    #[test]
    fn equal_priority_is_oldest_first() {
        let ordered = ordered_indices(vec![candidate(false, 95, 2, 2), candidate(false, 95, 1, 1)]);

        assert_eq!(ordered, vec![1, 2]);
    }

    #[test]
    fn popover_outranks_priority() {
        let ordered = ordered_indices(vec![candidate(false, 100, 0, 0), candidate(true, 50, 5, 1)]);

        assert_eq!(ordered, vec![1, 0]);
    }
}
