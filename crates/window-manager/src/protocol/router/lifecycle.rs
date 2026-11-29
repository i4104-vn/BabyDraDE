
use std::collections::{HashMap, HashSet};

use common::protocol::{
    BusError, BusErrorCode, Control, Envelope, Kind, MessageId, PeerId, PeerName, Target, Topic,
};

use super::state::{Peer, Router, State, PEERS_TOPIC};

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    pub fn new() -> Self {
        Self {
            next_peer_id: 1,
            next_message_id: 1,
            peers: HashMap::new(),
            names: HashMap::new(),
            pending: HashMap::new(),
            retained: HashMap::new(),
            offline: HashMap::new(),
        }
    }

    pub fn add_connection(&mut self) -> PeerId {
        self.insert_peer(None)
    }

    pub fn register_local(&mut self, name: PeerName) -> PeerId {
        let id = self.insert_peer(Some(name.clone()));
        self.names.insert(name, id);
        id
    }

    fn insert_peer(&mut self, name: Option<PeerName>) -> PeerId {
        let id = self.next_peer_id;
        self.next_peer_id = self.next_peer_id.wrapping_add(1);
        let state = if name.is_some() {
            State::Ready
        } else {
            State::AwaitingHello
        };
        self.peers.insert(
            id,
            Peer {
                name,
                state,
                subscriptions: HashSet::new(),
                outbox: Vec::new(),
            },
        );
        id
    }

    pub fn hello(&mut self, id: PeerId, name: PeerName) -> Result<(), BusError> {
        self.validate_handshake(id)?;
        self.check_name(id, &name)?;
        let welcome = self.welcome_frame(&name)?;
        if let Some(peer) = self.peers.get_mut(&id) {
            peer.name = Some(name.clone());
            peer.state = State::Ready;
            peer.outbox.push(welcome);
        }
        self.names.insert(name.clone(), id);
        self.flush_offline(id, &name);
        self.publish_control(
            Topic::from(PEERS_TOPIC),
            Control::PeerJoined { name },
            Some(id),
        );
        Ok(())
    }

    fn validate_handshake(&self, id: PeerId) -> Result<(), BusError> {
        match self.peers.get(&id).map(|peer| peer.state) {
            Some(State::AwaitingHello) => Ok(()),
            Some(State::Ready) => Err(BusError::new(
                BusErrorCode::InvalidPayload,
                "peer already completed the handshake",
            )),
            _ => Err(BusError::new(
                BusErrorCode::PeerUnavailable,
                "unknown or closing connection",
            )),
        }
    }

    fn check_name(&mut self, id: PeerId, name: &PeerName) -> Result<(), BusError> {
        let Some(owner) = self.names.get(name).copied() else {
            return Ok(());
        };
        let error = BusError::new(
            BusErrorCode::NameTaken,
            format!("peer name '{name}' is already used by connection {owner}"),
        );
        self.reject(id, name.clone(), error.clone(), 0);
        if let Some(peer) = self.peers.get_mut(&id) {
            peer.state = State::Closing;
        }
        Err(error)
    }

    fn welcome_frame(&mut self, name: &PeerName) -> Result<Envelope, BusError> {
        let payload = serde_json::to_value(Control::Welcome {
            name: name.clone(),
            peers: self.peers_list(),
        })
        .map_err(|error| BusError::new(BusErrorCode::InvalidPayload, error.to_string()))?;
        Ok(self.generated(Target::Router, Kind::Response, payload))
    }

    pub fn remove(&mut self, id: PeerId) {
        let Some(peer) = self.peers.remove(&id) else {
            return;
        };
        self.release_name(id, peer.name.as_ref());
        self.fail_pending(id);
        if let Some(name) = peer.name {
            self.publish_control(
                Topic::from(PEERS_TOPIC),
                Control::PeerLeft { name },
                Some(id),
            );
        }
    }

    fn release_name(&mut self, id: PeerId, name: Option<&PeerName>) {
        let Some(name) = name else {
            return;
        };
        if self.names.get(name) == Some(&id) {
            self.names.remove(name);
        }
    }

    fn fail_pending(&mut self, id: PeerId) {
        let keys: Vec<(PeerId, MessageId)> = self
            .pending
            .keys()
            .filter(|(target, origin)| *target == id || *origin == id)
            .copied()
            .collect();
        for key in keys {
            if let Some(pending) = self.pending.remove(&key) {
                if pending.origin != id {
                    let error = BusError::new(
                        BusErrorCode::PeerUnavailable,
                        format!("peer '{}' disconnected", pending.target_name),
                    );
                    self.reject(pending.origin, pending.origin_name, error, key.1);
                }
            }
        }
    }

    pub fn peers(&self) -> Vec<PeerName> {
        self.peers_list()
    }

    fn peers_list(&self) -> Vec<PeerName> {
        let mut names: Vec<PeerName> = self.names.keys().cloned().collect();
        names.sort();
        names
    }
}
