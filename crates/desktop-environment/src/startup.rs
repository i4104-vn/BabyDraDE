//! One-shot startup preloading on worker threads.
//!
//! GTK objects stay on the main thread. Workers only produce plain data (or
//! thread-safe objects such as `gdk::Texture`) and hand it back through a
//! channel whose receiver is polled by the main context.

use gtk4::glib;

/// Runs `load` on a named `threading` worker, then `apply` on the main context.
pub(crate) fn spawn_preload<T, L, A>(thread_name: &'static str, load: L, apply: A)
where
    T: Send + 'static,
    L: FnOnce() -> T + Send + 'static,
    A: FnOnce(T) + 'static,
{
    let (sender, mut receiver) = tokio::sync::mpsc::channel::<T>(1);

    glib::MainContext::default().spawn_local(async move {
        if let Some(value) = receiver.recv().await {
            apply(value);
        }
    });

    let spawned = threading::spawn_named(thread_name, move || {
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(load));
        match value {
            Ok(value) => {
                let _ = sender.blocking_send(value);
            }
            Err(_) => tracing::error!("{thread_name} preload panicked"),
        }
    });

    if let Err(error) = spawned {
        tracing::warn!("cannot start {thread_name}: {error}");
    }
}
