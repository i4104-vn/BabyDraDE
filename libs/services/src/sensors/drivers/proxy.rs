
use gio::glib::Variant;

use crate::sensors::Gravity;

const PROXY_NAME: &str = "net.hadess.SensorProxy";
const PROXY_PATH: &str = "/net/hadess/SensorProxy";
const PROXY_IFACE: &str = "net.hadess.SensorProxy";
const EARTH_GRAVITY: f64 = 9.80665;
const FLAT_GRAVITY: Gravity = Gravity { x: 0.0, y: 0.0 };
const PROPERTY_TIMEOUT_MS: i32 = 250;
const CLAIM_TIMEOUT_MS: i32 = 500;

fn gravity_from_orientation(value: &str) -> Option<Gravity> {
    match value {
        "normal" => Some(Gravity { x: 0.0, y: -1.0 }),
        "bottom-up" => Some(Gravity { x: 0.0, y: 1.0 }),
        "left-up" => Some(Gravity { x: 1.0, y: 0.0 }),
        "right-up" => Some(Gravity { x: -1.0, y: 0.0 }),
        _ => None,
    }
}

fn proxy_responds(connection: &gio::DBusConnection) -> bool {
    connection
        .call_sync(
            Some(PROXY_NAME),
            PROXY_PATH,
            "org.freedesktop.DBus.Properties",
            "Get",
            Some(&Variant::from((PROXY_IFACE, "HasAccelerometer"))),
            None,
            gio::DBusCallFlags::NONE,
            PROPERTY_TIMEOUT_MS,
            gio::Cancellable::NONE,
        )
        .is_ok()
}

pub(crate) struct ProxyClient {
    connection: gio::DBusConnection,
    claimed: bool,
}

impl std::fmt::Debug for ProxyClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyClient")
            .field("claimed", &self.claimed)
            .finish_non_exhaustive()
    }
}

impl ProxyClient {
    pub(crate) fn connect() -> Option<Self> {
        let system = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE).ok();
        if let Some(conn) = system {
            if proxy_responds(&conn) {
                return Some(Self {
                    connection: conn,
                    claimed: false,
                });
            }
            if let Ok(session) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
                if proxy_responds(&session) {
                    return Some(Self {
                        connection: session,
                        claimed: false,
                    });
                }
            }
            return Some(Self {
                connection: conn,
                claimed: false,
            });
        }
        let session = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
        Some(Self {
            connection: session,
            claimed: false,
        })
    }

    fn call(&self, method: &str, timeout: i32) -> Option<Variant> {
        self.connection
            .call_sync(
                Some(PROXY_NAME),
                PROXY_PATH,
                PROXY_IFACE,
                method,
                None,
                None,
                gio::DBusCallFlags::NONE,
                timeout,
                gio::Cancellable::NONE,
            )
            .ok()
    }

    fn property(&self, name: &str, timeout: i32) -> Option<Variant> {
        let reply = self
            .connection
            .call_sync(
                Some(PROXY_NAME),
                PROXY_PATH,
                "org.freedesktop.DBus.Properties",
                "Get",
                Some(&Variant::from((PROXY_IFACE, name))),
                None,
                gio::DBusCallFlags::NONE,
                timeout,
                gio::Cancellable::NONE,
            )
            .ok()?;
        reply.child_value(0).get::<Variant>()
    }

    pub(crate) fn has_accelerometer(&self) -> bool {
        self.property("HasAccelerometer", PROPERTY_TIMEOUT_MS)
            .and_then(|v| v.get::<bool>())
            .unwrap_or(false)
    }

    fn claim(&mut self) -> bool {
        if self.claimed {
            return true;
        }
        if self.call("ClaimAccelerometer", CLAIM_TIMEOUT_MS).is_some() {
            self.claimed = true;
        }
        self.claimed
    }

    pub(crate) fn read(&mut self) -> Option<Gravity> {
        if !self.claim() {
            return None;
        }
        if let Some(value) = self.property("Accelerate", PROPERTY_TIMEOUT_MS) {
            if let (Some(x), Some(y)) = (
                value.child_value(0).get::<f64>(),
                value.child_value(1).get::<f64>(),
            ) {
                return Some(Gravity {
                    x: x / EARTH_GRAVITY,
                    y: y / EARTH_GRAVITY,
                });
            }
        }
        let Some(value) = self.property("AccelerometerOrientation", PROPERTY_TIMEOUT_MS) else {
            self.claimed = false;
            return None;
        };
        let orientation = value.get::<String>()?;
        Some(gravity_from_orientation(&orientation).unwrap_or(FLAT_GRAVITY))
    }
}

#[cfg(test)]
mod tests {
    use super::gravity_from_orientation;
    use crate::sensors::Gravity;

    #[test]
    fn proxy_orientation_maps_to_gravity() {
        assert_eq!(
            gravity_from_orientation("normal"),
            Some(Gravity { x: 0.0, y: -1.0 })
        );
        assert_eq!(
            gravity_from_orientation("bottom-up"),
            Some(Gravity { x: 0.0, y: 1.0 })
        );
        assert_eq!(
            gravity_from_orientation("left-up"),
            Some(Gravity { x: 1.0, y: 0.0 })
        );
        assert_eq!(
            gravity_from_orientation("right-up"),
            Some(Gravity { x: -1.0, y: 0.0 })
        );
    }

    #[test]
    fn undefined_orientation_is_ignored() {
        assert_eq!(gravity_from_orientation("undefined"), None);
        assert_eq!(gravity_from_orientation("sideways"), None);
    }
}
