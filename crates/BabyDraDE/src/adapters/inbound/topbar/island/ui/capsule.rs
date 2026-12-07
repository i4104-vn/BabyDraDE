use super::super::registry;
use super::super::services::ipc;
use crate::adapters::inbound::topbar::island::engine::IslandEngine;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct IslandCapsule {
    root: gtk4::Box,
    _engine: Rc<RefCell<IslandEngine>>,
}

impl IslandCapsule {
    pub fn new(
        preload: &TopbarPreload,
        power_action: Arc<ExecutePowerActionHandler>,
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
        desktop: Arc<dyn DesktopPort>,
        recording: Arc<dyn RecordingPort>,
    ) -> Self {
        let engine = Rc::new(RefCell::new(IslandEngine::new()));
        let weak = Rc::downgrade(&engine);
        engine.borrow_mut().set_self_weak(weak);

        ipc::init();

        let capsule = engine.borrow().capsule();
        let click_engine = engine.clone();
        let click = gtk4::GestureClick::new();
        click.connect_pressed(move |_, _, _, _| {
            click_engine.borrow_mut().handle_click();
        });
        capsule.add_controller(click);

        let scroll_engine = engine.clone();
        let scroll = gtk4::EventControllerScroll::new(
            gtk4::EventControllerScrollFlags::VERTICAL | gtk4::EventControllerScrollFlags::DISCRETE,
        );
        scroll.connect_scroll(move |_, _, dy| {
            if dy == 0.0 {
                return gtk4::glib::Propagation::Proceed;
            }
            let direction = if dy > 0.0 { 1 } else { -1 };
            let rc = scroll_engine.clone();
            let handled = rc
                .try_borrow_mut()
                .is_ok_and(|mut engine| engine.cycle_stack(direction, &rc));
            if handled {
                gtk4::glib::Propagation::Stop
            } else {
                gtk4::glib::Propagation::Proceed
            }
        });
        capsule.add_controller(scroll);

        {
            let mut engine = engine.borrow_mut();
            registry::register_all(
                &mut engine,
                preload,
                power_action,
                reader,
                commands,
                desktop,
                recording,
            );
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
