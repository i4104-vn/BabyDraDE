use super::motion::popdown_popover_animated;
use super::*;

thread_local! {
    pub(super) static OPEN_MENUS: RefCell<Vec<Popover>> = const { RefCell::new(Vec::new()) };
    pub(super) static VISIBILITY_HOOK: RefCell<Option<Rc<dyn Fn(bool)>>> =
        const { RefCell::new(None) };
    pub(super) static BEFORE_OPEN_HOOK: RefCell<Option<Rc<dyn Fn()>>> =
        const { RefCell::new(None) };
}

pub fn set_visibility_hook(hook: impl Fn(bool) + 'static) {
    VISIBILITY_HOOK.with(|slot| *slot.borrow_mut() = Some(Rc::new(hook)));
}

pub fn set_before_open_hook(hook: impl Fn() + 'static) {
    BEFORE_OPEN_HOOK.with(|slot| *slot.borrow_mut() = Some(Rc::new(hook)));
}

pub(super) fn notify_before_open() {
    let hook = BEFORE_OPEN_HOOK.with(|slot| slot.borrow().clone());
    if let Some(hook) = hook {
        hook();
    }
}

pub(super) fn notify_visibility(open: bool) {
    let hook = VISIBILITY_HOOK.with(|slot| slot.borrow().clone());
    if let Some(hook) = hook {
        hook(open);
    }
}

pub fn dismiss_all() {
    let popovers = OPEN_MENUS.with(|menus| {
        let mut menus = menus.borrow_mut();
        menus.retain(|menu| menu.is_visible());
        menus.clone()
    });
    for popover in popovers {
        if popover.is_visible() {
            popdown_popover_animated(&popover);
        }
    }
}

pub(super) fn dismiss_open_except(except: &Popover) {
    let popovers = OPEN_MENUS.with(|menus| {
        let mut menus = menus.borrow_mut();
        menus.retain(|menu| menu == except || menu.is_visible());
        menus
            .iter()
            .filter(|menu| *menu != except && menu.is_visible())
            .cloned()
            .collect::<Vec<_>>()
    });
    for popover in popovers {
        popdown_popover_animated(&popover);
    }
}

pub fn any_open() -> bool {
    OPEN_MENUS.with(|menus| menus.borrow().iter().any(|menu| menu.is_visible()))
}

pub(super) fn wire_row_hover(btn: &Button) {
    let motion = gtk4::EventControllerMotion::new();
    let enter = btn.downgrade();
    let leave = btn.downgrade();
    motion.connect_enter(move |_, _, _| {
        if let Some(btn) = enter.upgrade() {
            btn.add_css_class("context-menu-row-hover");
        }
    });
    motion.connect_leave(move |_| {
        if let Some(btn) = leave.upgrade() {
            btn.remove_css_class("context-menu-row-hover");
        }
    });
    btn.add_controller(motion);
}

pub struct ContextMenu {
    pub(super) popover: Popover,
    pub(super) vbox: Box,
    pub(super) footer_box: Option<Box>,
    pub(super) active_subpopover: Rc<RefCell<Option<Popover>>>,
    pub(super) ancestor_popovers: Vec<Popover>,
    pub(super) pointer_point: Option<(f64, f64)>,
}

pub type ContextMenuBuilder = ContextMenu;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_open_reads_registry_without_mutating_it() {
        let before = OPEN_MENUS.with(|menus| menus.borrow().len());
        let expected = OPEN_MENUS.with(|menus| menus.borrow().iter().any(|m| m.is_visible()));
        assert_eq!(any_open(), expected);
        assert_eq!(any_open(), expected);
        assert_eq!(OPEN_MENUS.with(|menus| menus.borrow().len()), before);
    }
}
