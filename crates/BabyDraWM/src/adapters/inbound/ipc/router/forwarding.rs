use super::state::{Pending, Retained, Router, State};
use common::constants::protocol::RETAINED_MESSAGE_TTL;
use common::protocol::{BusError, BusErrorCode, Envelope, PeerId, PeerName, Target, Topic};
use std::time::Instant;

impl Router {
    pub(super) fn route_request(
        &mut self,
        from: PeerId,
        origin_name: PeerName,
        envelope: Envelope,
    ) {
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

    pub(super) fn route_response(&mut self, from: PeerId, envelope: Envelope) {
        if let Some(pending) = self.pending.remove(&(from, envelope.id)) {
            self.push_to(pending.origin, envelope);
        }
    }

    pub(super) fn route_event(&mut self, from: PeerId, envelope: Envelope) {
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
            .map(std::time::Duration::from_millis)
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
