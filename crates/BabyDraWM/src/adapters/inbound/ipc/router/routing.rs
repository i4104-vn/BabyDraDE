use super::state::{Router, State};
use common::protocol::{BusError, BusErrorCode, Control, Envelope, Kind, PeerId, PeerName, Target};

impl Router {
    pub fn route(&mut self, from: PeerId, mut envelope: Envelope) {
        let Some((state, origin_name)) = self.validate_frame(from, &envelope) else {
            return;
        };
        if state == State::AwaitingHello {
            self.route_hello(from, &origin_name, &envelope);
            return;
        }
        envelope.source = origin_name.clone();
        self.route_ready(from, origin_name, envelope);
    }

    fn validate_frame(&mut self, from: PeerId, envelope: &Envelope) -> Option<(State, PeerName)> {
        let (state, name) = match self.peers.get(&from) {
            Some(peer) if peer.state != State::Closing => {
                (peer.state, peer.name.clone().unwrap_or_default())
            }
            _ => return None,
        };
        if !envelope.is_current() {
            let error = BusError::new(
                BusErrorCode::InvalidPayload,
                format!("unsupported protocol version {}", envelope.version),
            );
            self.reject(from, name, error, envelope.id);
            return None;
        }
        Some((state, name))
    }

    fn route_hello(&mut self, from: PeerId, origin_name: &str, envelope: &Envelope) {
        let request = envelope.target == Target::Router && envelope.kind == Kind::Request;
        let hello = request.then(|| envelope.control()).flatten();
        if let Some(Control::Hello { name }) = hello {
            let _ = self.hello(from, name);
            return;
        }
        let error = BusError::new(
            BusErrorCode::InvalidTarget,
            "first frame must be a hello request to the router",
        );
        self.reject(from, origin_name.to_string(), error, envelope.id);
        if let Some(peer) = self.peers.get_mut(&from) {
            peer.state = State::Closing;
        }
    }

    fn route_ready(&mut self, from: PeerId, origin_name: PeerName, envelope: Envelope) {
        if envelope.kind == Kind::Response {
            self.route_response(from, envelope);
            return;
        }
        if envelope.target == Target::Router {
            self.route_control(from, origin_name, envelope);
            return;
        }
        match envelope.kind {
            Kind::Request => self.route_request(from, origin_name, envelope),
            Kind::Event => self.route_event(from, envelope),
            Kind::Response | Kind::Error => {}
        }
    }

    fn route_control(&mut self, from: PeerId, origin_name: PeerName, envelope: Envelope) {
        match (envelope.kind, envelope.control()) {
            (Kind::Request, Some(Control::Subscribe { topic })) => {
                let _ = self.subscribe(from, topic);
            }
            (Kind::Request, Some(Control::Unsubscribe { topic })) => {
                let _ = self.unsubscribe(from, &topic);
            }
            _ => {
                let error = BusError::new(
                    BusErrorCode::InvalidPayload,
                    "unsupported router control frame",
                );
                self.reject(from, origin_name, error, envelope.id);
            }
        }
    }
}
