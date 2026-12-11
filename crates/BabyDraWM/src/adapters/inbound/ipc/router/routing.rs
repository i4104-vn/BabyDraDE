use super::state::{Pending, Retained, Router, State};
use common::constants::protocol::RETAINED_MESSAGE_TTL;
use common::protocol::{
    BusError, BusErrorCode, Control, Envelope, Kind, PeerId, PeerName, Target, Topic,
};
use std::time::{Duration, Instant};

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

    fn route_request(&mut self, from: PeerId, origin_name: PeerName, envelope: Envelope) {
        let Some((target_id, target_name)) = self.request_peer(from, &origin_name, &envelope)
        else {
            return;
        };
        self.pending.insert(
            (target_id, envelope.id),
            Pending {
                origin: from,
                origin_name,
                target_name,
                started: Instant::now(),
            },
        );
        self.push_to(target_id, envelope);
    }

    fn request_peer(
        &mut self,
        from: PeerId,
        origin_name: &str,
        envelope: &Envelope,
    ) -> Option<(PeerId, PeerName)> {
        let Target::Peer(name) = &envelope.target else {
            let error = BusError::new(
                BusErrorCode::InvalidTarget,
                "requests must address one peer",
            );
            self.reject(from, origin_name.to_string(), error, envelope.id);
            return None;
        };
        let name = name.clone();
        let target = self.names.get(&name).copied();
        let ready = target
            .and_then(|id| self.peers.get(&id))
            .is_some_and(|peer| peer.state == State::Ready);
        if let Some(id) = target.filter(|_| ready) {
            return Some((id, name));
        }
        let error = BusError::new(
            BusErrorCode::PeerUnavailable,
            format!("peer '{name}' is not registered"),
        );
        self.reject(from, origin_name.to_string(), error, envelope.id);
        None
    }

    fn route_response(&mut self, from: PeerId, envelope: Envelope) {
        if let Some(pending) = self.pending.remove(&(from, envelope.id)) {
            self.push_to(pending.origin, envelope);
        }
    }

    fn route_event(&mut self, from: PeerId, envelope: Envelope) {
        match envelope.target.clone() {
            Target::Peer(name) => self.route_peer_event(name, envelope),
            Target::Topic(topic) => self.route_topic_event(from, topic, envelope),
            Target::Broadcast => self.route_broadcast_event(from, envelope),
            Target::Router => {}
        }
    }

    fn route_peer_event(&mut self, name: PeerName, envelope: Envelope) {
        let target = self.names.get(&name).copied();
        let ready = target
            .and_then(|id| self.peers.get(&id))
            .is_some_and(|peer| peer.state == State::Ready);
        if let Some(id) = target.filter(|_| ready) {
            self.push_to(id, envelope);
        } else {
            self.queue_offline(name, envelope);
        }
    }

    fn route_topic_event(&mut self, from: PeerId, topic: Topic, envelope: Envelope) {
        let subscribers: Vec<PeerId> = self
            .peers
            .iter()
            .filter(|(id, peer)| {
                peer.state == State::Ready && **id != from && peer.subscriptions.contains(&topic)
            })
            .map(|(id, _)| *id)
            .collect();
        for id in subscribers {
            self.push_to(id, envelope.clone());
        }
        if envelope.retained {
            self.retain_event(topic, envelope);
        }
    }

    fn retain_event(&mut self, topic: Topic, envelope: Envelope) {
        let now = Instant::now();
        let ttl = envelope
            .ttl_ms
            .map(Duration::from_millis)
            .unwrap_or(RETAINED_MESSAGE_TTL);
        self.retained.insert(
            topic,
            Retained {
                envelope,
                expires_at: now.checked_add(ttl).unwrap_or(now),
            },
        );
    }

    fn route_broadcast_event(&mut self, from: PeerId, envelope: Envelope) {
        let recipients: Vec<PeerId> = self
            .peers
            .iter()
            .filter(|(id, peer)| peer.state == State::Ready && **id != from)
            .map(|(id, _)| *id)
            .collect();
        for id in recipients {
            self.push_to(id, envelope.clone());
        }
    }
}
