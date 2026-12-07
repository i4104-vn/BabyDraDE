use super::{DriverManager, Gravity, RotationDriver};
use common::threading::WorkerHandle;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const DRAIN_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct RotationWorker {
    name: String,
    samples: Receiver<Gravity>,
    _thread: Option<WorkerHandle>,
}

impl RotationWorker {
    pub fn spawn(mut driver: DriverManager) -> std::io::Result<Self> {
        let name = driver.name().to_owned();
        let interval = driver.poll_interval();
        let (sender, samples) = mpsc::channel();
        let thread = common::threading::spawn_worker("babydra-rotation", move |stop| loop {
            if let Some(gravity) = driver.read() {
                if sender.send(gravity).is_err() {
                    break;
                }
            }
            if stop.sleep_or_stop(interval) {
                break;
            }
        })?;
        Ok(Self {
            name,
            samples,
            _thread: Some(thread),
        })
    }

    pub fn try_read(&mut self) -> Option<Gravity> {
        let mut latest = None;
        while let Ok(gravity) = self.samples.try_recv() {
            latest = Some(gravity);
        }
        latest
    }
}

impl RotationDriver for RotationWorker {
    fn name(&self) -> &str {
        &self.name
    }

    fn read(&mut self) -> Option<Gravity> {
        self.try_read()
    }

    fn poll_interval(&self) -> Duration {
        DRAIN_INTERVAL
    }
}

#[cfg(test)]
mod tests {
    use super::RotationWorker;
    use crate::sensors::{DriverFactory, DriverSelection, Gravity, RotationDriver};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    fn worker_with(samples: Vec<Gravity>) -> RotationWorker {
        let (sender, receiver) = mpsc::channel();
        for sample in samples {
            sender.send(sample).expect("send sample");
        }
        RotationWorker {
            name: "fake".into(),
            samples: receiver,
            _thread: None,
        }
    }

    #[test]
    fn try_read_discards_stale_samples_and_keeps_the_newest() {
        let mut worker = worker_with(vec![Gravity { x: 0.0, y: 1.0 }, Gravity { x: 1.0, y: 0.0 }]);
        assert_eq!(worker.try_read(), Some(Gravity { x: 1.0, y: 0.0 }));
    }

    #[test]
    fn try_read_returns_none_when_no_sample_is_pending() {
        let mut worker = worker_with(Vec::new());
        assert_eq!(worker.try_read(), None);
    }

    static READS: AtomicUsize = AtomicUsize::new(0);

    #[derive(Debug)]
    struct CountingDriver;

    impl RotationDriver for CountingDriver {
        fn name(&self) -> &str {
            "counting"
        }

        fn read(&mut self) -> Option<Gravity> {
            READS.fetch_add(1, Ordering::SeqCst);
            None
        }

        fn poll_interval(&self) -> Duration {
            Duration::from_millis(10)
        }
    }

    fn counting_driver() -> Option<Box<dyn RotationDriver>> {
        Some(Box::new(CountingDriver))
    }

    #[test]
    fn dropping_worker_stops_its_polling_thread() {
        READS.store(0, Ordering::SeqCst);
        let factory = DriverFactory::default().register("counting", &[], counting_driver);
        let worker = RotationWorker::spawn(factory.create(DriverSelection::Auto))
            .expect("spawn rotation worker");

        let deadline = Instant::now() + Duration::from_secs(2);
        while READS.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert!(
            READS.load(Ordering::SeqCst) > 0,
            "worker never started polling"
        );

        drop(worker);
        std::thread::sleep(Duration::from_millis(50));
        let reads_after_drop = READS.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(
            READS.load(Ordering::SeqCst),
            reads_after_drop,
            "worker kept polling after it was dropped"
        );
    }
}
