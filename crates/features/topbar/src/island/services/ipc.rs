use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

type Callback = Box<dyn Fn()>;

thread_local! {
    static TRIGGERS: RefCell<HashMap<&'static str, Vec<Callback>>> = RefCell::new(HashMap::new());
}

const CLIPBOARD: &str = "clipboard";
const POWER: &str = "power";
const RECORDING: &str = "recording";

const INTROSPECTION_XML: &str = r#"
<node>
  <interface name='org.babydra.Island'>
    <method name='ShowClipboard'/>
    <method name='ToggleClipboard'/>
    <method name='ShowPower'/>
    <method name='TogglePower'/>
    <method name='ShowRecording'/>
  </interface>
</node>"#;

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static ATTEMPTS: AtomicU32 = AtomicU32::new(0);
const MAX_INIT_ATTEMPTS: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_secs(2);

enum Command {
    Trigger(&'static str),
    Retry,
}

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
    if attempt > MAX_INIT_ATTEMPTS {
        tracing::warn!("giving up on island D-Bus registration after {MAX_INIT_ATTEMPTS} attempts");
        INITIALIZED.store(false, Ordering::SeqCst);
        return;
    }

    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Command>();
    let retry_tx = sender.clone();
    glib::MainContext::default().spawn_local(async move {
        while let Some(command) = receiver.recv().await {
            match command {
                Command::Trigger(topic) => fire(topic),
                Command::Retry => {
                    let _ = glib::timeout_add_local_once(RETRY_DELAY, || {
                        init();
                    });
                }
            }
        }
    });

    if let Err(error) = threading::spawn_named("babydra-island-ipc", move || {
        let context = glib::MainContext::new();
        let main_loop = glib::MainLoop::new(Some(&context), false);

        let services = context
            .with_thread_default(move || {
                let connection =
                    gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>)
                        .map_err(|error| tracing::warn!("island D-Bus connect failed: {error}"))
                        .ok()?;
                let node = gio::DBusNodeInfo::for_xml(INTROSPECTION_XML)
                    .map_err(|error| tracing::warn!("island introspection XML failed: {error}"))
                    .ok()?;
                let interface = node.lookup_interface("org.babydra.Island").or_else(|| {
                    tracing::warn!("island D-Bus interface missing from introspection");
                    None
                })?;

                let tx = sender;
                let registration = connection
                    .register_object("/org/babydra/Island", &interface)
                    .method_call(move |_, _, _, _, method, _, invocation| {
                        let topic = match method {
                            "ShowClipboard" | "ToggleClipboard" => {
                                Some(Command::Trigger(CLIPBOARD))
                            }
<<<<<<< HEAD
                            invocation.return_value(None);
                        })
                        .build()
                        .map_err(|error| {
                            tracing::warn!("island D-Bus registration failed: {error}");
                        })
                        .ok()?;
=======
                            "ShowPower" | "TogglePower" => Some(Command::Trigger(POWER)),
                            "ShowRecording" => Some(Command::Trigger(RECORDING)),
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
>>>>>>> refs/remotes/origin/main

                let owner = gio::bus_own_name_on_connection(
                    &connection,
                    "org.babydra.Island",
                    gio::BusNameOwnerFlags::NONE,
                    |_, _| {},
                    |_, _| {},
                );
                Some((connection, registration, owner))
            })
            .ok()
            .flatten();

<<<<<<< HEAD
            if services.is_none() {
                INITIALIZED.store(false, Ordering::SeqCst);
                if attempt < MAX_INIT_ATTEMPTS {
                    let _ = retry_tx.send(Command::Retry);
                } else {
                    tracing::warn!("island D-Bus service unavailable; triggers stay disabled");
                }
                return;
=======
        if services.is_none() {
            INITIALIZED.store(false, Ordering::SeqCst);
            if attempt < MAX_INIT_ATTEMPTS {
                let _ = retry_tx.send(Command::Retry);
            } else {
                tracing::warn!("island D-Bus service unavailable; triggers stay disabled");
>>>>>>> refs/remotes/origin/main
            }
            return;
        }
        main_loop.run();
    }) {
        tracing::warn!("cannot start island IPC thread: {error}");
        INITIALIZED.store(false, Ordering::SeqCst);
        if attempt < MAX_INIT_ATTEMPTS {
            let _ = glib::timeout_add_local_once(RETRY_DELAY, init);
        }
    }
}
