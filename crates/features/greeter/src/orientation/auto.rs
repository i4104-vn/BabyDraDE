use services::sensors::rotation::{
    DriverFactory, DriverSelection, RotationDriver, RotationTracker, RotationWorker,
};
use std::{cell::RefCell, collections::HashMap, error::Error, rc::Rc};
use wayland_client::protocol::wl_output::Transform;

use super::outputs::{connect_outputs, OutputConnection};

struct RotationSession {
    driver: RotationWorker,
    tracker: RotationTracker,
    outputs: OutputConnection,
    baselines: HashMap<String, Transform>,
}

impl RotationSession {
    fn new(driver: RotationWorker) -> Result<Self, Box<dyn Error>> {
        let outputs = connect_outputs()?;
        let baselines = outputs.state.transforms.clone();
        Ok(Self {
            driver,
            tracker: RotationTracker::new(),
            outputs,
            baselines,
        })
    }

    /// Applies the latest gravity delta to every output when the driver has new data.
    fn poll(&mut self) {
        let _ = self.outputs.queue.dispatch_pending(&mut self.outputs.state);
        let Some(gravity) = self.driver.read() else {
            return;
        };
        if self.outputs.state.heads.is_empty() {
            return;
        }
        let Some(steps) = self.tracker.update(gravity) else {
            return;
        };
        let serial = self.outputs.state.serial.unwrap_or(self.outputs.serial);

        let configuration = self
            .outputs
            .manager
            .create_configuration(serial, &self.outputs.qh, ());
        for (name, head) in &self.outputs.state.heads {
            let base = self
                .baselines
                .get(name)
                .copied()
                .unwrap_or(Transform::Normal);
            configuration
                .enable_head(head, &self.outputs.qh, ())
                .set_transform(rotate_wl(base, steps));
        }
        configuration.apply();
        let _ = self.outputs.connection.flush();
        tracing::info!("greeter: auto-rotated outputs by {steps} quarter turn(s)");
    }
}

/// Starts a periodic auto-rotation loop when an accelerometer driver is available.
pub(super) fn start_auto_rotate() {
    let manager = DriverFactory::with_builtins().create(DriverSelection::Auto);
    if manager.name() == "none" {
        tracing::info!("greeter: no accelerometer driver available; auto-rotate skipped");
        return;
    }
    let driver = match RotationWorker::spawn(manager) {
        Ok(driver) => driver,
        Err(err) => {
            tracing::warn!("greeter: cannot start rotation worker: {err}");
            return;
        }
    };
    let interval = driver.poll_interval();
    let session = match RotationSession::new(driver) {
        Ok(session) => Rc::new(RefCell::new(session)),
        Err(error) => {
            tracing::warn!("greeter: cannot start auto-rotate: {error}");
            return;
        }
    };
    tracing::info!("greeter: auto-rotate enabled");
    glib::timeout_add_local(interval, move || {
        if let Ok(mut session) = session.try_borrow_mut() {
            session.poll();
        }
        glib::ControlFlow::Continue
    });
}

pub(super) fn rotate_wl(transform: Transform, steps: u8) -> Transform {
    let mut result = transform;
    for _ in 0..steps % 4 {
        result = match result {
            Transform::Normal => Transform::_90,
            Transform::_90 => Transform::_180,
            Transform::_180 => Transform::_270,
            Transform::_270 => Transform::Normal,
            Transform::Flipped => Transform::Flipped90,
            Transform::Flipped90 => Transform::Flipped180,
            Transform::Flipped180 => Transform::Flipped270,
            Transform::Flipped270 => Transform::Flipped,
            _ => result,
        };
    }
    result
}
