use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

static SPAWNED: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();

/// Tracks live poller workers so one name can never own two threads.
struct PollerName(&'static str);

impl PollerName {
    fn claim(name: &'static str) -> Option<Self> {
        let spawned = SPAWNED.get_or_init(|| Mutex::new(HashSet::new()));
        let mut spawned = spawned.lock().unwrap_or_else(|error| error.into_inner());
        spawned.insert(name).then_some(Self(name))
    }
}

impl Drop for PollerName {
    fn drop(&mut self) {
        let spawned = SPAWNED.get_or_init(|| Mutex::new(HashSet::new()));
        let mut spawned = spawned.lock().unwrap_or_else(|error| error.into_inner());
        spawned.remove(&self.0);
    }
}

pub fn spawn_poller<T, R, F>(name: &'static str, interval: Duration, read: R, on_change: F)
where
    T: Send + 'static,
    R: Fn() -> T + Send + 'static,
    F: Fn(T) + 'static,
{
    let Some(name_guard) = PollerName::claim(name) else {
        return;
    };

    let (sender, mut receiver) = tokio::sync::mpsc::channel::<T>(1);

    glib::MainContext::default().spawn_local(async move {
        while let Some(value) = receiver.recv().await {
            let mut latest = value;
            while let Ok(newer) = receiver.try_recv() {
                latest = newer;
            }
            on_change(latest);
        }
    });

    if let Err(err) = common::threading::spawn_registered(name, move |stop| {
        let _guard = name_guard;
        while !stop.sleep_or_stop(interval) {
            if sender.try_send(read()).is_err() && sender.is_closed() {
                break;
            }
        }
    }) {
        tracing::warn!("failed to spawn poller {name}: {err}");
    }
}

pub fn spawn_cached_poller<T, R>(
    name: &'static str,
    interval: Duration,
    initial: T,
    read: R,
) -> Rc<RefCell<T>>
where
    T: Send + 'static,
    R: Fn() -> T + Send + 'static,
{
    let cache = Rc::new(RefCell::new(initial));
    let (sender, mut receiver) = tokio::sync::mpsc::channel::<T>(1);

    let _ = common::threading::spawn_registered(name, move |stop| loop {
        if sender.try_send(read()).is_err() && sender.is_closed() {
            break;
        }
        if stop.sleep_or_stop(interval) {
            break;
        }
    });

    let main_cache = cache.clone();
    glib::MainContext::default().spawn_local(async move {
        while let Some(value) = receiver.recv().await {
            let mut latest = value;
            while let Ok(newer) = receiver.try_recv() {
                latest = newer;
            }
            *main_cache.borrow_mut() = latest;
        }
    });

    cache
}
