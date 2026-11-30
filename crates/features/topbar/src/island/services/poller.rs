use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

pub fn spawn_poller<T, R, F>(name: &'static str, interval: Duration, read: R, on_change: F)
where
    T: Send + 'static,
    R: Fn() -> T + Send + 'static,
    F: Fn(T) + 'static,
{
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

    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || loop {
            std::thread::sleep(interval);
            if sender.try_send(read()).is_err() && sender.is_closed() {
                break;
            }
        })
        .ok();
}

/// Polls on a background thread and exposes the latest sample through a shared cell.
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

    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || loop {
            if sender.try_send(read()).is_err() && sender.is_closed() {
                break;
            }
            std::thread::sleep(interval);
        })
        .ok();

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
