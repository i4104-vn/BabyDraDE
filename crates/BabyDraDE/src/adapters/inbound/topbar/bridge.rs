use common::protocol::Event;
use std::{cell::RefCell, rc::Rc};

type ImeListener = Rc<dyn Fn(&Event)>;

thread_local! {
    static IME_LISTENERS: RefCell<Vec<ImeListener>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn dispatch_ime_event(event: &Event) {
    if !matches!(event, Event::ImeStateChanged { .. }) {
        return;
    }

    let listeners = IME_LISTENERS.with(|slot| slot.borrow().clone());
    for listener in listeners {
        listener(event);
    }
}

pub fn on_ime_event(callback: impl Fn(&Event) + 'static) {
    IME_LISTENERS.with(|slot| slot.borrow_mut().push(Rc::new(callback)));
}
