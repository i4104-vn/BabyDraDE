use super::state::{Offline, Router, State, PEER_OFFLINE_LIMIT, PEER_OFFLINE_TTL, ROUTER_SOURCE};
use common::protocol::{
    BusError, BusErrorCode, Control, Envelope, Kind, MessageId, PeerId, PeerName, Target, Topic,
    REQUEST_TIMEOUT,
};
use std::time::{Duration, Instant};

impl Router {
    pub fn subscribe(&mut self, id: PeerId, topic: Topic) -> Result<(), BusError> {
        {
            let peer = self.peers.get_mut(&id).ok_or_else(|| {
                BusError::new(BusErrorCode::PeerUnavailable, "unknown connection")
            })?;
            if peer.state != State::Ready {
                return Err(BusError::new(
                    BusErrorCode::InvalidPayload,
                    "peer has not completed the handshake",
                ));
            }
            peer.subscriptions.insert(topic.clone());
        }
        if let Some(retained) = self.retained.get(&topic).cloned() {
            let mut envelope = retained.envelope;
            envelope.retained = true;
            envelope.target = Target::Topic(topic);
            self.push_to(id, envelope);
        }
        Ok(())
    }

    pub fn unsubscribe(&mut self, id: PeerId, topic: &str) -> Result<(), BusError> {
        match self.peers.get_mut(&id) {
            Some(peer) if peer.state == State::Ready => {
                peer.subscriptions.remove(topic);
                Ok(())
            }
            Some(_) => Err(BusError::new(
                BusErrorCode::InvalidPayload,
                "peer has not completed the handshake",
            )),
            None => Err(BusError::new(
                BusErrorCode::PeerUnavailable,
                "unknown connection",
            )),
        }
    }

    pub fn take_outbox(&mut self, id: PeerId) -> Vec<Envelope> {
        self.peers
            .get_mut(&id)
            .map(|peer| std::mem::take(&mut peer.outbox))
            .unwrap_or_default()
    }

    pub fn tick(&mut self, now: Instant) {
        self.expire_pending(now);
        self.retained.retain(|_, entry| entry.expires_at > now);
        self.expire_offline(now);
    }

    fn expire_pending(&mut self, now: Instant) {
        let expired: Vec<(PeerId, MessageId)> = self
            .pending
            .iter()
            .filter(|(_, pending)| {
                now.saturating_duration_since(pending.started) >= REQUEST_TIMEOUT
            })
            .map(|(key, _)| *key)
            .collect();
        for key in expired {
            if let Some(pending) = self.pending.remove(&key) {
                let error = BusError::new(
                    BusErrorCode::Timeout,
                    format!("request to '{}' timed out", pending.target_name),
                );
                self.reject(pending.origin, &pending.origin_name, &error, key.1);
            }
        }
    }

    fn expire_offline(&mut self, now: Instant) {
        for queue in self.offline.values_mut() {
            queue.retain(|entry| entry.expires_at > now);
        }
        self.offline.retain(|_, queue| !queue.is_empty());
    }

    fn next_id(&mut self) -> MessageId {
        let id = self.next_message_id;
        self.next_message_id = self.next_message_id.wrapping_add(1);
        id
    }

    pub(super) fn generated(
        &mut self,
        target: Target,
        kind: Kind,
        payload: serde_json::Value,
    ) -> Envelope {
        let mut envelope = Envelope::new(self.next_id(), target, kind, payload);
        envelope.source = ROUTER_SOURCE.to_string();
        envelope
    }

    pub(super) fn push_to(&mut self, id: PeerId, envelope: Envelope) {
        if let Some(peer) = self.peers.get_mut(&id) {
            peer.outbox.push(envelope);
        }
    }

    pub(super) fn reject(
        &mut self,
        origin: PeerId,
        origin_name: &str,
        error: &BusError,
        id: MessageId,
    ) {
        let Ok(payload) = serde_json::to_value(error) else {
            return;
        };
        let mut envelope =
            self.generated(Target::Peer(origin_name.to_string()), Kind::Error, payload);
        envelope.id = id;
        self.push_to(origin, envelope);
    }

    pub(super) fn publish_control(
        &mut self,
        topic: &Topic,
        control: &Control,
        except: Option<PeerId>,
    ) {
        let Ok(payload) = serde_json::to_value(control) else {
            return;
        };
        let envelope = self.generated(Target::Topic(topic.clone()), Kind::Event, payload);
        let subscribers: Vec<PeerId> = self
            .peers
            .iter()
            .filter(|(id, peer)| {
                peer.state == State::Ready
                    && Some(**id) != except
                    && peer.subscriptions.contains(topic)
            })
            .map(|(id, _)| *id)
            .collect();
        for id in subscribers {
            self.push_to(id, envelope.clone());
        }
    }

    pub(super) fn queue_offline(&mut self, name: PeerName, envelope: Envelope) {
        let now = Instant::now();
        let ttl = envelope
            .ttl_ms
            .map_or(PEER_OFFLINE_TTL, Duration::from_millis);
        let expires_at = now.checked_add(ttl).unwrap_or(now);
        let queue = self.offline.entry(name).or_default();
        queue.retain(|entry| entry.expires_at > now);
        if queue.len() >= PEER_OFFLINE_LIMIT {
            queue.remove(0);
        }
        queue.push(Offline {
            envelope,
            expires_at,
        });
    }

    pub(super) fn flush_offline(&mut self, id: PeerId, name: &str) {
        let Some(queue) = self.offline.remove(name) else {
            return;
        };
        let now = Instant::now();
        for entry in queue {
            if entry.expires_at > now {
                self.push_to(id, entry.envelope);
            }
        }
    }
}
