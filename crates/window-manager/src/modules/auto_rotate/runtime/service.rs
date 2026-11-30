use smithay::reexports::calloop::{timer::Timer, EventLoop};

use services::sensors::rotation::{DriverFactory, DriverSelection, RotationDriver, RotationWorker};

use crate::app::state::CalloopData;

use super::super::controller::AutoRotate;

/// Starts the rotation worker and a timer that polls it when auto-rotation is enabled.
pub(crate) fn spawn(event_loop: &mut EventLoop<'_, CalloopData>) {
    let config = services::config::load_display_config();
    if !config.auto_rotate.unwrap_or(true) {
        tracing::info!("auto-rotate disabled by configuration");
        return;
    }

    let selection = DriverSelection::from_config(config.auto_rotate_driver.as_deref());
    let manager = DriverFactory::with_builtins().create(selection);
    if manager.name() == "none" {
        tracing::warn!(
            "auto-rotate: iio-sensor-proxy is not available on the system bus. \
             Install it with 'sudo pacman -S iio-sensor-proxy', make sure the \
             D-Bus system bus is running, then verify with 'monitor-sensor'."
        );
        return;
    }
    let worker = match RotationWorker::spawn(manager) {
        Ok(worker) => worker,
        Err(err) => {
            tracing::warn!("cannot start auto-rotate worker: {err}");
            return;
        }
    };
    let mut controller = AutoRotate::new(worker);
    tracing::info!(driver = controller.driver_name(), "auto-rotate enabled");

    if let Err(err) = event_loop.handle().insert_source(
        Timer::from_duration(controller.poll_interval()),
        move |_, _, data: &mut CalloopData| {
            let interval = controller.poll_interval();
            controller.poll(data);
            smithay::reexports::calloop::timer::TimeoutAction::ToDuration(interval)
        },
    ) {
        tracing::warn!("cannot start auto-rotate timer: {err}");
    }
}
