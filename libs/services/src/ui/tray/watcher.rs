use std::collections::BTreeSet;
use std::sync::Mutex;

use gio::glib::VariantDict;

use super::discovery::{find_sni_path, refresh};
use super::items::publish_snapshot;
use super::registration::{register_watcher, request_watcher_name};
use super::{
    HostState, DBUS_IFACE, DBUS_NAME, DBUS_PATH, HOST_STATE, ITEM_IFACE, PROPERTIES_IFACE,
    REFRESH_INTERVAL, WATCHER_IFACE, WATCHER_NAME,
};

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

#[allow(deprecated)]
pub(super) fn subscribe_property_changes(connection: &gio::DBusConnection, service: &str) {
    if state()
        .lock()
        .map(|state| state.property_subscriptions.contains(service))
        .unwrap_or(false)
    {
        return;
    }

    let subscription_target = service.to_string();
    let tracked_target = subscription_target.clone();
    let _ = connection.signal_subscribe(
        Some(service),
        Some(PROPERTIES_IFACE),
        Some("PropertiesChanged"),
        None,
        Some(ITEM_IFACE),
        gio::DBusSignalFlags::NONE,
        move |conn, _sender, _path, _interface, _signal, parameters| {
            let changed = VariantDict::new(Some(&parameters.child_value(1)));
            let invalidated: Vec<String> = parameters.child_value(2).get().unwrap_or_default();
            let status = changed.lookup::<String>("Status").ok().flatten();
            let relevant = changed.contains("IconName")
                || changed.contains("Title")
                || changed.contains("Status")
                || invalidated
                    .iter()
                    .any(|name| name == "IconName" || name == "Title" || name == "Status");
            if !relevant {
                return;
            }
            if status.as_deref() == Some("Passive") {
                if let Ok(mut state) = state().lock() {
                    state
                        .registered
                        .retain(|(service, _)| service != &subscription_target);
                    state.probed.remove(&subscription_target);
                }
            }
            publish_snapshot(conn);
        },
    );

    if let Ok(mut state) = state().lock() {
        state.property_subscriptions.insert(tracked_target);
    }
}

fn subscribe_to_registered_items(connection: &gio::DBusConnection) {
    let services: BTreeSet<String> = state()
        .lock()
        .map(|state| {
            let mut services: BTreeSet<String> = state.probed.keys().cloned().collect();
            services.extend(state.registered.iter().map(|(service, _)| service.clone()));
            services
        })
        .unwrap_or_default();

    for service in services {
        subscribe_property_changes(connection, &service);
    }
}

#[allow(deprecated)]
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
                subscribe_to_registered_items(&timer_connection);
                glib::ControlFlow::Continue
            },
        );
        refresh_source.attach(Some(&context));

        let _ = connection.signal_subscribe(
            None,
            Some(WATCHER_IFACE),
            Some("StatusNotifierItemRegistered"),
            None,
            None,
            gio::DBusSignalFlags::NONE,
            |conn, _sender, _path, _interface, _signal, parameters| {
                let Some(service) = parameters.child_value(0).str().map(str::to_string) else {
                    return;
                };
                let path = find_sni_path(conn, &service);
                if let Ok(mut state) = state().lock() {
                    state.probed.insert(service.clone(), path.clone());
                    if let Some(path) = path {
                        state.registered.insert((service.clone(), path));
                    }
                }
                subscribe_property_changes(conn, &service);
                publish_snapshot(conn);
            },
        );

        let _ = connection.signal_subscribe(
            None,
            Some(WATCHER_IFACE),
            Some("StatusNotifierItemUnregistered"),
            None,
            None,
            gio::DBusSignalFlags::NONE,
            |conn, _sender, _path, _interface, _signal, parameters| {
                let Some(service) = parameters.child_value(0).str().map(str::to_string) else {
                    return;
                };
                if let Ok(mut state) = state().lock() {
                    state.registered.retain(|(name, _)| name != &service);
                    state.probed.remove(&service);
                }
                publish_snapshot(conn);
            },
        );

        let _ = connection.signal_subscribe(
            Some(DBUS_NAME),
            Some(DBUS_IFACE),
            Some("NameOwnerChanged"),
            Some(DBUS_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            |conn, _sender, _path, _interface, _signal, parameters| {
                if parameters.child_value(0).str() == Some(WATCHER_NAME) {
                    refresh(conn);
                }
            },
        );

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
