use super::context::{IslandCtx, IslandFeature};
use super::handle::IslandViewHandle;
use crate::domain::island::{ordered_indices, ViewCandidate, ViewState};
use common::enums::HoverState;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Instant;

pub(crate) struct ViewRecord {
    pub(crate) feature: Rc<RefCell<dyn IslandFeature>>,
    pub(crate) container: gtk4::Box,
    pub(crate) state: Rc<ViewState>,
}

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

pub(crate) fn tick_features(
    views: &[ViewRecord],
    capsule: &gtk4::Box,
    self_weak: &Weak<RefCell<super::IslandEngine>>,
) {
    for view in views {
        let ctx = IslandCtx::new(
            capsule.clone(),
            IslandViewHandle {
                state: view.state.clone(),
            },
            self_weak.clone(),
            view.feature.borrow().id(),
        );
        if let Ok(mut feature) = view.feature.try_borrow_mut() {
            feature.tick(&ctx);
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

pub(crate) fn next_stack_target(stack: &[usize], current: Option<usize>, direction: i32) -> usize {
    let position = current
        .and_then(|index| stack.iter().position(|&candidate| candidate == index))
        .unwrap_or(0);
    let len = stack.len() as i32;
    let next = (position as i32 + direction).rem_euclid(len) as usize;
    stack[next]
}

pub(crate) fn manual_should_clear(
    views: &[ViewRecord],
    stack: &[usize],
    manual: usize,
    manual_seq: u64,
) -> bool {
    if !stack.contains(&manual) {
        return true;
    }
    let Some(auto) = stack.first().copied() else {
        return true;
    };
    if auto == manual {
        return false;
    }
    let auto_priority = views[auto].feature.borrow().priority();
    let auto_seq = views[auto].state.request_seq();
    let manual_priority = views[manual].feature.borrow().priority();
    auto_priority > manual_priority && auto_seq > manual_seq
}
