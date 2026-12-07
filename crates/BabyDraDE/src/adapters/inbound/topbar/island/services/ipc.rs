use common::constants::island::{
    ISLAND_CLIPBOARD_TOPIC, ISLAND_INTROSPECTION_XML, ISLAND_METHOD_SHOW_CLIPBOARD,
    ISLAND_METHOD_SHOW_POWER, ISLAND_METHOD_SHOW_RECORDING, ISLAND_METHOD_TOGGLE_CLIPBOARD,
    ISLAND_METHOD_TOGGLE_POWER, ISLAND_POWER_TOPIC, ISLAND_RECORDING_TOPIC,
};
use common::constants::topbar::{
    ISLAND_BUS_NAME, ISLAND_INTERFACE, ISLAND_MAX_INIT_ATTEMPTS, ISLAND_OBJECT_PATH,
    ISLAND_RETRY_DELAY,
};
use common::enums::IslandIpcCommand;
use common::threading;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

type Callback = Box<dyn Fn()>;

thread_local! {
    static TRIGGERS: RefCell<HashMap<&'static str, Vec<Callback>>> = RefCell::new(HashMap::new());
}

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static ATTEMPTS: AtomicU32 = AtomicU32::new(0);

pub fn register_trigger(topic: &'static str, callback: impl Fn() + 'static) {
    TRIGGERS.with(|triggers| {
        triggers
            .borrow_mut()
            .entry(topic)
            .or_default()
            .push(Box::new(callback));
    });
}

pub fn trigger(topic: &'static str) {
    fire(topic);
}

fn fire(topic: &str) {
    TRIGGERS.with(|triggers| {
        if let Ok(triggers) = triggers.try_borrow() {
            if let Some(callbacks) = triggers.get(topic) {
                for callback in callbacks {
                    callback();
                }
            }
        }
    });
}

pub fn init() {
    if INITIALIZED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    let attempt = ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1;
    if attempt > ISLAND_MAX_INIT_ATTEMPTS {
        tracing::warn!(
            "giving up on island D-Bus registration after {ISLAND_MAX_INIT_ATTEMPTS} attempts"
        );
        INITIALIZED.store(false, Ordering::SeqCst);
        return;
    }

    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<IslandIpcCommand>();
    let retry_tx = sender.clone();
    glib::MainContext::default().spawn_local(async move {
        while let Some(command) = receiver.recv().await {
            match command {
                IslandIpcCommand::Trigger(topic) => fire(topic),
                IslandIpcCommand::Retry => {
                    let _ = glib::timeout_add_local_once(ISLAND_RETRY_DELAY, || {
                        init();
                    });
                }
            }
        }
    });

    if let Err(error) = threading::spawn_registered("babydra-island-ipc", move |stop| {
        let context = glib::MainContext::new();
        let main_loop = glib::MainLoop::new(Some(&context), false);
        let loop_for_stop = main_loop.clone();
        let stop_watch = context.with_thread_default(|| {
            glib::timeout_add_local(Duration::from_millis(200), move || {
                if stop.is_stopped() {
                    loop_for_stop.quit();
                    return glib::ControlFlow::Break;
                }
                glib::ControlFlow::Continue
            });
        });
        let _ = stop_watch;

        let services = context
            .with_thread_default(move || {
                let connection =
                    gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>)
                        .map_err(|error| tracing::warn!("island D-Bus connect failed: {error}"))
                        .ok()?;
                let node = gio::DBusNodeInfo::for_xml(ISLAND_INTROSPECTION_XML)
                    .map_err(|error| tracing::warn!("island introspection XML failed: {error}"))
                    .ok()?;
                let interface = node.lookup_interface(ISLAND_INTERFACE).or_else(|| {
                    tracing::warn!("island D-Bus interface missing from introspection");
                    None
                })?;

                let tx = sender;
                let registration = connection
                    .register_object(ISLAND_OBJECT_PATH, &interface)
                    .method_call(move |_, _, _, _, method, _, invocation| {
                        let topic = match method {
                            ISLAND_METHOD_SHOW_CLIPBOARD | ISLAND_METHOD_TOGGLE_CLIPBOARD => {
                                Some(IslandIpcCommand::Trigger(ISLAND_CLIPBOARD_TOPIC))
                            }
                            ISLAND_METHOD_SHOW_POWER | ISLAND_METHOD_TOGGLE_POWER => {
                                Some(IslandIpcCommand::Trigger(ISLAND_POWER_TOPIC))
                            }
                            ISLAND_METHOD_SHOW_RECORDING => {
                                Some(IslandIpcCommand::Trigger(ISLAND_RECORDING_TOPIC))
                            }
                            _ => None,
                        };
                        if let Some(topic) = topic {
                            let _ = tx.send(topic);
                        }
                        invocation.return_value(None);
                    })
                    .build()
                    .map_err(|error| {
                        tracing::warn!("island D-Bus registration failed: {error}");
                    })
                    .ok()?;

                let owner = gio::bus_own_name_on_connection(
                    &connection,
                    ISLAND_BUS_NAME,
                    gio::BusNameOwnerFlags::NONE,
                    |_, _| {},
                    |_, _| {},
                );
                Some((connection, registration, owner))
            })
            .ok()
            .flatten();

        if services.is_none() {
            INITIALIZED.store(false, Ordering::SeqCst);
            if attempt < ISLAND_MAX_INIT_ATTEMPTS {
                let _ = retry_tx.send(IslandIpcCommand::Retry);
            } else {
                tracing::warn!("island D-Bus service unavailable; triggers stay disabled");
            }
            return;
        }
        main_loop.run();
    }) {
        tracing::warn!("cannot start island IPC thread: {error}");
        INITIALIZED.store(false, Ordering::SeqCst);
        if attempt < ISLAND_MAX_INIT_ATTEMPTS {
            let _ = glib::timeout_add_local_once(ISLAND_RETRY_DELAY, init);
        }
    }
}
