use crate::adapters::inbound::{desktop, topbar};
use crate::adapters::outbound::capture::SystemCaptureAdapter;
use crate::adapters::outbound::desktop::SystemDesktopAdapter;
use crate::adapters::outbound::island::recording::SystemRecordingAdapter;
use crate::adapters::outbound::protocol;
use crate::adapters::outbound::system::power::SystemPowerAdapter;
use crate::adapters::outbound::system::topbar::SystemTopbarAdapter;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{
    CapturePort, DesktopPort, MetricsReadPort, RecordingPort, TopbarCommandPort, TopbarReadPort,
    WindowReadPort,
};
use crate::application::queries::{LeftPillQueryHandler, TopbarQueryHandler};
use crate::bootstrap::lock;
use common::constants::application::BABYDRA_APPLICATION_ID;
use common::protocol::Event;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::Application;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
struct AppRuntime {
    left_pill_query: Arc<LeftPillQueryHandler>,
    topbar_query: Arc<TopbarQueryHandler>,
    topbar_reader: Arc<dyn TopbarReadPort>,
    power_action: Arc<ExecutePowerActionHandler>,
    topbar_commands: Arc<dyn TopbarCommandPort>,
    desktop_port: Arc<dyn DesktopPort>,
    capture_port: Arc<dyn CapturePort>,
    recording_port: Arc<dyn RecordingPort>,
}

pub fn run() {
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "wayland");
    }

    let app = Application::builder()
        .application_id(BABYDRA_APPLICATION_ID)
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        ui_kit::init_theme();
        SystemTopbarAdapter::initialize_runtime();
    });

    let system_adapter = Arc::new(SystemTopbarAdapter::default());
    let windows: Arc<dyn WindowReadPort> = system_adapter.clone();
    let metrics: Arc<dyn MetricsReadPort> = system_adapter.clone();
    let reader: Arc<dyn TopbarReadPort> = system_adapter.clone();
    let runtime = AppRuntime {
        left_pill_query: Arc::new(LeftPillQueryHandler::new(windows, metrics)),
        topbar_query: Arc::new(TopbarQueryHandler::new(reader.clone())),
        topbar_reader: reader,
        power_action: Arc::new(ExecutePowerActionHandler::new(Arc::new(SystemPowerAdapter))),
        topbar_commands: system_adapter,
        desktop_port: Arc::new(SystemDesktopAdapter),
        capture_port: Arc::new(SystemCaptureAdapter),
        recording_port: Arc::new(SystemRecordingAdapter),
    };
    app.connect_activate(move |app| {
        attach(app, runtime.clone());
    });

    app.run_with_args::<&str>(&[]);
}

fn attach(app: &Application, runtime: AppRuntime) {
    desktop::attach(app, runtime.desktop_port.clone());
    topbar::attach(
        app,
        runtime.left_pill_query,
        runtime.topbar_query,
        runtime.topbar_reader,
        runtime.power_action,
        runtime.topbar_commands,
        runtime.desktop_port.clone(),
        runtime.recording_port,
    );

    crate::adapters::inbound::lock::preload_wallpaper(runtime.desktop_port.clone());

    let app = app.clone();
    let preload_desktop = runtime.desktop_port.clone();
    glib::timeout_add_local(Duration::from_millis(50), move || {
        for event in protocol::drain() {
            match event {
                Event::ConfigReloaded => {
                    desktop::bridge::mark_reload();
                    crate::adapters::inbound::lock::preload_wallpaper(preload_desktop.clone());
                }
                Event::LockScreen => lock::request(),
                event @ Event::ImeStateChanged { .. } => topbar::bridge::dispatch_ime_event(&event),
                _ => {}
            }
        }

        if lock::take_request() {
            lock::show(
                &app,
                runtime.desktop_port.clone(),
                runtime.capture_port.clone(),
            );
        }

        glib::ControlFlow::Continue
    });
}
