
use std::io;
use std::sync::PoisonError;
use std::time::{Duration, Instant};

use serde::Serialize;

use common::protocol::writer::{lock, to_value};
use common::protocol::{Control, Envelope, Incoming, Kind, Message, MessageId, PeerName, Target};

use super::bus::Bus;
use super::state::{ReaderPending, REQUEST_TIMEOUT};

impl Bus {
    pub fn send<T: Serialize>(&self, target: impl Into<Target>, body: &T) -> io::Result<MessageId> {
        let id = self.writer.allocate_id();
        self.emit(id, target.into(), Kind::Event, to_value(body)?)
    }

    pub fn request<T: Serialize>(
        &self,
        target: impl Into<Target>,
        body: &T,
    ) -> io::Result<MessageId> {
        let id = self.writer.allocate_id();
        let target = target.into();
        let name = match &target {
            Target::Peer(name) => name.clone(),
            Target::Topic(topic) => topic.clone(),
            Target::Broadcast => "broadcast".to_string(),
            Target::Router => "router".to_string(),
        };
        let payload = to_value(body)?;
        let deadline = Instant::now()
            .checked_add(REQUEST_TIMEOUT)
            .unwrap_or_else(Instant::now);
        lock(&self.state.pending).insert(
            id,
            ReaderPending {
                deadline,
                target: name,
            },
        );
        if let Err(error) = self.emit(id, target, Kind::Request, payload) {
            lock(&self.state.pending).remove(&id);
            return Err(error);
        }
        Ok(id)
    }

    pub fn respond<T: Serialize>(&self, request: &Message, body: &T) -> io::Result<MessageId> {
        self.emit(
            request.id,
            Target::Peer(request.source.clone()),
            Kind::Response,
            to_value(body)?,
        )
    }

    pub fn publish<T: Serialize>(&self, topic: &str, body: &T) -> io::Result<MessageId> {
        self.publish_frame(topic, body, false, None)
    }

    pub fn publish_retained<T: Serialize>(
        &self,
        topic: &str,
        body: &T,
        ttl: Duration,
    ) -> io::Result<MessageId> {
        let ttl_ms = u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX);
        self.publish_frame(topic, body, true, Some(ttl_ms))
    }

    fn publish_frame<T: Serialize>(
        &self,
        topic: &str,
        body: &T,
        retained: bool,
        ttl_ms: Option<u64>,
    ) -> io::Result<MessageId> {
        let mut envelope = Envelope::new(
            self.writer.allocate_id(),
            Target::Topic(topic.to_string()),
            Kind::Event,
            to_value(body)?,
        );
        envelope.retained = retained;
        envelope.ttl_ms = ttl_ms;
        self.writer.write_frame(&envelope)?;
        Ok(envelope.id)
    }

    fn control(&self, control: &Control) -> io::Result<()> {
        self.emit(
            self.writer.allocate_id(),
            Target::Router,
            Kind::Request,
            to_value(control)?,
        )?;
        Ok(())
    }

    pub fn subscribe(&self, topic: &str) -> io::Result<()> {
        self.control(&Control::Subscribe {
            topic: topic.to_string(),
        })
    }

    pub fn unsubscribe(&self, topic: &str) -> io::Result<()> {
        self.control(&Control::Unsubscribe {
            topic: topic.to_string(),
        })
    }

    pub fn try_recv(&self) -> Option<Incoming> {
        let mut messages = lock(&self.state.inbox.messages);
        self.prune(&mut messages);
        messages.pop_front()
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<Incoming> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .unwrap_or_else(Instant::now);
        let mut messages = lock(&self.state.inbox.messages);
        loop {
            self.prune(&mut messages);
            if let Some(incoming) = messages.pop_front() {
                return Some(incoming);
            }
            let now = Instant::now();
            if now >= deadline {
                self.prune(&mut messages);
                return messages.pop_front();
            }
            let (guard, _) = self
                .state
                .inbox
                .wake
                .wait_timeout(messages, deadline.saturating_duration_since(now))
                .unwrap_or_else(PoisonError::into_inner);
            messages = guard;
        }
    }

    pub fn drain(&self) -> Vec<Incoming> {
        let mut messages = lock(&self.state.inbox.messages);
        self.prune(&mut messages);
        messages.drain(..).collect()
    }

    pub fn peers(&self) -> Vec<PeerName> {
        self.state
            .peers
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
