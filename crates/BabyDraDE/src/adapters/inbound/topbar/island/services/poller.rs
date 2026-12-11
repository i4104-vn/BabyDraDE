use common::threading;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::mpsc::{channel, Receiver};

static SPAWNED: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();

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

fn spawn_latest_receiver<T, F>(mut receiver: Receiver<T>, on_change: F)
where
    T: Send + 'static,
    F: Fn(T) + 'static,
{
    glib::MainContext::default().spawn_local(async move {
        while let Some(value) = receiver.recv().await {
            let mut latest = value;
            while let Ok(newer) = receiver.try_recv() {
                latest = newer;
            }
            on_change(latest);
        }
    });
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

    let (sender, receiver) = channel::<T>(1);
    spawn_latest_receiver(receiver, on_change);

    if let Err(err) = threading::spawn_registered(name, move |stop| {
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
    let (sender, receiver) = channel::<T>(1);

    if let Err(err) = threading::spawn_registered(name, move |stop| loop {
        if sender.try_send(read()).is_err() && sender.is_closed() {
            break;
        }
        if stop.sleep_or_stop(interval) {
            break;
        }
    }) {
        tracing::warn!("failed to spawn cached poller {name}: {err}");
    }

    let main_cache = cache.clone();
    spawn_latest_receiver(receiver, move |latest| {
        *main_cache.borrow_mut() = latest;
    });

    cache
}
