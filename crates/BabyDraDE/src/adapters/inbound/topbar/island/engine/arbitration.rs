use super::ViewRecord;
use crate::domain::island::{ordered_indices, ViewCandidate};
use common::enums::HoverState;
use std::time::Instant;

pub(crate) fn refresh_requests(views: &[ViewRecord], now: Instant, hover: HoverState) {
    let hovered = matches!(hover, HoverState::Hovered);
    for view in views {
        let (alive, popover_open, hover_keep) = {
            let feature = view.feature.borrow();
            (
                feature.is_alive(),
                feature.is_popover_open(),
                feature.hover_keep(),
            )
        };
        let hover_kept = hovered && hover_keep && view.state.requested();
        if alive || popover_open || hover_kept {
            view.state.request();
        } else {
            view.state.expire_if_due(now);
        }
    }
}

pub(crate) fn ordered_requests(views: &[ViewRecord]) -> Vec<usize> {
    let candidates = views
        .iter()
        .enumerate()
        .filter(|(_, view)| view.state.requested())
        .map(|(index, view)| {
            let feature = view.feature.borrow();
            ViewCandidate {
                popover_open: feature.is_popover_open(),
                priority: feature.priority(),
                request_seq: view.state.request_seq(),
                index,
            }
        })
        .collect();

    ordered_indices(candidates)
}
