use super::control::{attach_tray, create_status_section};
use super::island::IslandCapsule;
use super::skeleton::reveal_icons_left_to_right;
use super::{island, overlay};
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use common::constants::topbar::DISMISS_NAMESPACE;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};
use ui_kit::overlay::context_menu;

thread_local! {
    static DISMISS_LAYER: RefCell<Option<ApplicationWindow>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TopbarHealth {
    is_healthy: Rc<Cell<bool>>,
}

impl TopbarHealth {
    pub(crate) fn is_healthy(&self) -> bool {
        self.is_healthy.get()
    }

    pub(super) fn mark_healthy(&self) -> bool {
        !self.is_healthy.replace(true)
    }
}

#[derive(Clone)]
pub(super) struct StatusGate {
    pub(super) window: ApplicationWindow,
    pub(super) right_stack: gtk4::Stack,
    pub(super) clock: gtk4::Button,
    pub(super) island_anchor: gtk4::Stack,
    pub(super) health: TopbarHealth,
    pub(super) reader: Arc<dyn TopbarReadPort>,
    pub(super) commands: Arc<dyn TopbarCommandPort>,
    pub(super) desktop: Arc<dyn DesktopPort>,
    pub(super) recording: Arc<dyn RecordingPort>,
    pub(super) preload: Rc<RefCell<Option<Rc<TopbarPreload>>>>,
    pub(super) tray_preload: Rc<RefCell<Option<Rc<TopbarPreload>>>>,
    pub(super) right_section: Rc<RefCell<Option<gtk4::Box>>>,
    pub(super) island: Rc<RefCell<Option<IslandCapsule>>>,
    pub(super) started: Rc<Cell<bool>>,
    pub(super) tray_started: Rc<Cell<bool>>,
}

impl StatusGate {
    pub(super) fn schedule(&self) {
        if !self.health.is_healthy() {
            return;
        }
        if !self.started.get() {
            let Some(preload) = self.preload.borrow().clone() else {
                return;
            };
            self.started.set(true);
            let section = create_status_section(
                &self.window,
                &preload,
                &self.clock,
                self.reader.clone(),
                self.commands.clone(),
            );
            reveal_icons_left_to_right(section.upcast_ref());
            self.right_stack.add_named(&section, Some("content"));
            self.right_stack.set_visible_child_name("content");
            *self.right_section.borrow_mut() = Some(section);
        }
        if !self.tray_started.get() {
            let (Some(section), Some(preload)) = (
                self.right_section.borrow().clone(),
                self.tray_preload.borrow().clone(),
            ) else {
                return;
            };
            self.tray_started.set(true);
            attach_tray(
                &section,
                &self.window,
                self.island_anchor.clone(),
                {
                    let island = self.island.clone();
                    Rc::new(move || island.borrow().as_ref().is_some_and(IslandCapsule::is_open))
                },
                &self.health,
                &preload,
                self.reader.clone(),
                self.commands.clone(),
            );
        }
    }
}

pub(super) fn install_dismiss_layer(app: &Application) {
    DISMISS_LAYER.with(|slot| *slot.borrow_mut() = Some(create_dismiss_layer(app)));
    context_menu::set_visibility_hook(|open| {
        DISMISS_LAYER.with(|slot| {
            if let Some(window) = slot.borrow().as_ref() {
                window.set_visible(open);
            }
        });
    });
    context_menu::set_before_open_hook(overlay::dismiss_panels_and_island_popovers);
    ui_kit::overlay::set_before_animation_hook(overlay::cancel_exiting_overlays);
}

fn create_dismiss_layer(app: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("BabyDraDE Dismiss Layer")
        .decorated(false)
        .build();
    window.add_css_class("dismiss-layer");

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Bottom,
            keyboard_mode: KeyboardMode::None,
            exclusive_zone: 0,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some(DISMISS_NAMESPACE),
        },
    );

    let gesture = gtk4::GestureClick::new();
    let catcher = window.clone();
    gesture.connect_pressed(move |_, _, _, _| {
        catcher.set_visible(false);
        context_menu::dismiss_all();
        island::ui::popover::dismiss_all_popovers();
    });
    window.add_controller(gesture);
    window.set_visible(false);
    window
}

#[cfg(test)]
mod tests {
    use super::TopbarHealth;

    #[test]
    fn health_transitions_once() {
        let health = TopbarHealth::default();

        assert!(!health.is_healthy());
        assert!(health.mark_healthy());
        assert!(health.is_healthy());
        assert!(!health.mark_healthy());
        assert!(health.is_healthy());
    }
}
