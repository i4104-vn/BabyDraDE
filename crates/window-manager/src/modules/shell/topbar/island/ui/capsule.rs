use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::modules::shell::topbar::island::engine::IslandEngine;

#[derive(Clone)]
pub struct IslandCapsule {
    root: gtk4::Box,
    _engine: Rc<RefCell<IslandEngine>>,
}

impl IslandCapsule {
    pub fn new() -> Self {
        let engine = Rc::new(RefCell::new(IslandEngine::new()));
        let weak = Rc::downgrade(&engine);
        engine.borrow_mut().set_self_weak(weak);

        crate::modules::shell::topbar::island::ipc::init();

        let capsule = engine.borrow().capsule();
        crate::modules::shell::topbar::island::services::shortcuts::init();
        let click_engine = engine.clone();
        let click = gtk4::GestureClick::new();
        click.connect_pressed(move |_, _, _, _| {
            click_engine.borrow_mut().handle_click();
        });
        capsule.add_controller(click);

        {
            let mut engine = engine.borrow_mut();
            crate::modules::shell::topbar::island::registry::register_all(&mut engine);
        }

        let tick_engine = engine.clone();
        glib::timeout_add_local(Duration::from_millis(250), move || {
            let rc = tick_engine.clone();
            rc.borrow_mut().tick(&rc);
            glib::ControlFlow::Continue
        });

        let root = engine.borrow().root();
        Self {
            root,
            _engine: engine,
        }
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.root
    }

    pub fn is_open(&self) -> bool {
        self._engine.borrow().displayed.is_some()
    }
}

impl Default for IslandCapsule {
    fn default() -> Self {
        Self::new()
    }
}
