//! Shared worker-thread primitives for BabyDraDE apps.
//!
//! Long-lived workers use one stop-signal + join protocol so a process can
//! shut them all down without waiting out their polling intervals.

mod registry;
mod stop;
mod worker;

pub use registry::{register, registry, shutdown_all, spawn_registered, WorkerRegistry};
pub use stop::{stop_channel, StopReceiver, StopSender};
pub use worker::{spawn_named, spawn_worker, WorkerHandle};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    #[test]
    fn worker_exits_on_signal_without_waiting_out_interval() {
        let exited = Arc::new(AtomicBool::new(false));
        let worker_exited = Arc::clone(&exited);
        let worker = spawn_worker("test-signal", move |stop| {
            while !stop.sleep_or_stop(Duration::from_secs(60)) {}
            worker_exited.store(true, Ordering::Release);
        })
        .expect("worker should spawn");

        let started = Instant::now();
        worker.shutdown();
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "shutdown waited out the interval"
        );
        assert!(
            exited.load(Ordering::Acquire),
            "worker did not observe the stop signal"
        );
    }

    #[test]
    fn stop_signal_wakes_sleep_immediately() {
        let (sender, receiver) = stop_channel();
        sender.stop();
        assert!(receiver.sleep_or_stop(Duration::from_secs(60)));
    }

    #[test]
    fn sleep_times_out_without_a_stop_signal() {
        let (_sender, receiver) = stop_channel();
        assert!(!receiver.sleep_or_stop(Duration::from_millis(1)));
    }

    #[test]
    fn registry_signals_every_worker_before_joining() {
        let registry = WorkerRegistry::new();
        let flags: Vec<Arc<AtomicBool>> =
            (0..3).map(|_| Arc::new(AtomicBool::new(false))).collect();
        for flag in &flags {
            let worker_flag = Arc::clone(flag);
            let worker = spawn_worker("test-registry", move |stop| {
                while !stop.sleep_or_stop(Duration::from_secs(60)) {}
                worker_flag.store(true, Ordering::Release);
            })
            .expect("worker should spawn");
            registry.register(worker);
        }

        registry.shutdown_all();
        assert!(
            flags.iter().all(|flag| flag.load(Ordering::Acquire)),
            "some workers missed the shutdown signal"
        );
    }

    #[test]
    fn dropping_the_handle_stops_the_worker() {
        let (done_tx, done_rx) = mpsc::channel();
        let worker = spawn_worker("test-drop", move |stop| {
            while !stop.sleep_or_stop(Duration::from_secs(60)) {}
            let _ = done_tx.send(());
        })
        .expect("worker should spawn");

        drop(worker);

        assert!(
            done_rx.recv_timeout(Duration::from_secs(2)).is_ok(),
            "worker kept running after its handle was dropped"
        );
    }

    #[test]
    fn registry_shutdown_is_idempotent() {
        let registry = WorkerRegistry::new();
        let (done_tx, done_rx) = mpsc::channel();
        let worker = spawn_worker("test-idempotent", move |stop| {
            while !stop.sleep_or_stop(Duration::from_secs(60)) {}
            let _ = done_tx.send(());
        })
        .expect("worker should spawn");
        registry.register(worker);

        registry.shutdown_all();
        registry.shutdown_all();

        assert!(
            done_rx.recv_timeout(Duration::from_secs(2)).is_ok(),
            "worker did not exit on repeated shutdown"
        );
    }

    #[test]
    fn is_stopped_reflects_signal_without_blocking() {
        let (sender, receiver) = stop_channel();
        assert!(!receiver.is_stopped());
        sender.stop();
        assert!(receiver.is_stopped());
    }

    #[test]
    fn registry_spawn_tracks_and_shuts_down_worker() {
        let registry = WorkerRegistry::new();
        assert!(registry.is_empty());

        let exited = Arc::new(AtomicBool::new(false));
        let worker_exited = Arc::clone(&exited);
        registry
            .spawn("test-reg-spawn", move |stop| {
                while !stop.sleep_or_stop(Duration::from_secs(60)) {}
                worker_exited.store(true, Ordering::Release);
            })
            .expect("worker should spawn");

        assert_eq!(registry.len(), 1);
        registry.shutdown_all();
        assert!(registry.is_empty());
        assert!(exited.load(Ordering::Acquire));
    }
}
