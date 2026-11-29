
use std::sync::Mutex;

use super::discovery::refresh;
use super::registration::{register_watcher, request_watcher_name};
use super::{HostState, HOST_STATE, REFRESH_INTERVAL};

pub(super) const WATCHER_XML: &str = r#"
<node>
  <interface name="org.kde.StatusNotifierWatcher">
    <method name="RegisterStatusNotifierItem">
      <arg type="s" name="identifier" direction="in"/>
    </method>
    <method name="RegisterStatusNotifierHost">
      <arg type="s" name="service" direction="in"/>
    </method>
    <signal name="StatusNotifierItemRegistered">
      <arg type="s" name="service"/>
    </signal>
    <signal name="StatusNotifierItemUnregistered">
      <arg type="s" name="service"/>
    </signal>
    <signal name="StatusNotifierHostRegistered"/>
    <property name="RegisteredStatusNotifierItems" type="as" access="read"/>
    <property name="IsStatusNotifierHostRegistered" type="b" access="read"/>
    <property name="ProtocolVersion" type="i" access="read"/>
  </interface>
</node>
"#;

pub(super) fn state() -> &'static Mutex<HostState> {
    HOST_STATE.get_or_init(|| Mutex::new(HostState::default()))
}

pub(crate) fn run() {
    let context = glib::MainContext::new();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);

    let setup = context.with_thread_default(|| {
        let Some(connection) =
            gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()
        else {
            tracing::debug!("no session bus available; tray icons are disabled");
            let _ = sender.send(None);
            return;
        };

        let owns_watcher = request_watcher_name(&connection);
        if let Err(err) = register_watcher(&connection) {
            tracing::warn!("failed to export status notifier watcher: {err}");
        }
        if !owns_watcher {
            tracing::debug!("status notifier watcher name is owned by another host");
        }

        let timer_connection = connection.clone();
        let refresh_source = glib::timeout_source_new(
            REFRESH_INTERVAL,
            Some("babydra-tray-refresh"),
            glib::Priority::DEFAULT,
            move || {
                refresh(&timer_connection);
                glib::ControlFlow::Continue
            },
        );
        refresh_source.attach(Some(&context));

        let _ = sender.send(Some(connection));
    });
    if let Err(err) = setup {
        tracing::warn!("failed to configure tray host main context: {err}");
        return;
    }

    let Ok(Some(_connection)) = receiver.recv() else {
        return;
    };
    let main_loop = glib::MainLoop::new(Some(&context), false);
    main_loop.run();
}
