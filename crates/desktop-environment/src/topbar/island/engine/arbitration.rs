use super::ViewRecord;
use std::cmp::Ordering;
use std::time::Instant;

type Candidate = (bool, u32, u64, usize);

fn compare_candidates(a: &Candidate, b: &Candidate) -> Ordering {
    b.0.cmp(&a.0)
        .then_with(|| b.1.cmp(&a.1))
        .then_with(|| a.2.cmp(&b.2))
        .then_with(|| a.3.cmp(&b.3))
}

pub(crate) fn refresh_requests(views: &[ViewRecord], now: Instant, hovered: bool) {
    for view in views {
        let (alive, popover_open, hover_keep) = {
            let feature = view.feature.borrow();
            (
                feature.is_alive(),
                feature.is_popover_open(),
                feature.hover_keep(),
            )
        };
        let hover_kept = hovered && hover_keep && view.state.requested.get();
        if alive || popover_open || hover_kept {
            view.state.request();
        } else {
            view.state.expire_if_due(now);
        }
    }
}

/// Active views ordered for display: popovers first, then highest priority,
/// then oldest request first for equal priorities.
pub(crate) fn ordered_requests(views: &[ViewRecord]) -> Vec<usize> {
    let mut candidates: Vec<Candidate> = views
        .iter()
        .enumerate()
        .filter(|(_, view)| view.state.requested.get())
        .map(|(index, view)| {
            let feature = view.feature.borrow();
            (
                feature.is_popover_open(),
                feature.priority(),
                view.state.request_seq.get(),
                index,
            )
        })
        .collect();

    candidates.sort_by(compare_candidates);
    candidates
        .into_iter()
        .map(|(_, _, _, index)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(mut candidates: Vec<Candidate>) -> Vec<usize> {
        candidates.sort_by(compare_candidates);
        candidates
            .into_iter()
            .map(|(_, _, _, index)| index)
            .collect()
    }

    #[test]
    fn higher_priority_comes_first() {
        let ordered = order(vec![(false, 50, 0, 0), (false, 95, 5, 1)]);
        assert_eq!(ordered, vec![1, 0]);
    }

    #[test]
    fn equal_priority_is_oldest_first() {
        let ordered = order(vec![(false, 95, 2, 2), (false, 95, 1, 1)]);
        assert_eq!(ordered, vec![1, 2]);
    }

    #[test]
    fn popover_outranks_priority() {
        let ordered = order(vec![(false, 100, 0, 0), (true, 50, 5, 1)]);
        assert_eq!(ordered, vec![1, 0]);
    }
}
