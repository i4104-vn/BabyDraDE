use std::io::{self, ErrorKind};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use serde::Serialize;

use common::protocol::{Control, Envelope, Kind, Message, MessageId, PeerName, Target, Writer};

fn to_value<T: Serialize>(body: &T) -> io::Result<serde_json::Value> {
    serde_json::to_value(body).map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))
}

struct FrameContext {
    target: Target,
    kind: Kind,
    payload: serde_json::Value,
    id: Option<MessageId>,
    retained: bool,
    ttl_ms: Option<u64>,
}

impl FrameContext {
    fn write(self, writer: &Writer) -> io::Result<MessageId> {
        let id = self.id.unwrap_or_else(|| writer.allocate_id());
        let mut envelope = Envelope::new(id, self.target, self.kind, self.payload);
        envelope.retained = self.retained;
        envelope.ttl_ms = self.ttl_ms;
        writer.write_frame(&envelope)?;
        Ok(envelope.id)
    }
}

#[derive(Clone)]
pub struct BusSender {
    writer: Writer,
    name: PeerName,
}

impl BusSender {
    pub fn new(stream: UnixStream, name: PeerName) -> Self {
        Self {
            writer: Writer::new(stream),
            name,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn emit(
        &self,
        target: Target,
        kind: Kind,
        payload: serde_json::Value,
        id: Option<MessageId>,
    ) -> io::Result<MessageId> {
        FrameContext {
            target,
            kind,
            payload,
            id,
            retained: false,
            ttl_ms: None,
        }
        .write(&self.writer)
    }

    pub fn send<T: Serialize>(&self, target: impl Into<Target>, body: &T) -> io::Result<MessageId> {
        self.emit(target.into(), Kind::Event, to_value(body)?, None)
    }

    pub fn request<T: Serialize>(
        &self,
        target: impl Into<Target>,
        body: &T,
    ) -> io::Result<MessageId> {
        self.emit(target.into(), Kind::Request, to_value(body)?, None)
    }

    pub fn respond<T: Serialize>(&self, request: &Message, body: &T) -> io::Result<MessageId> {
        self.emit(
            Target::Peer(request.source.clone()),
            Kind::Response,
            to_value(body)?,
            Some(request.id),
        )
    }

    fn publish_frame<T: Serialize>(
        &self,
        topic: &str,
        body: &T,
        retained: bool,
        ttl_ms: Option<u64>,
    ) -> io::Result<MessageId> {
        let id = self.writer.allocate_id();
        FrameContext {
            target: Target::Topic(topic.to_string()),
            kind: Kind::Event,
            payload: to_value(body)?,
            id: Some(id),
            retained,
            ttl_ms,
        }
        .write(&self.writer)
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

    fn control(&self, control: &Control) -> io::Result<()> {
        let envelope = Envelope::new(
            self.writer.allocate_id(),
            Target::Router,
            Kind::Request,
            to_value(control)?,
        );
        self.writer.write_frame(&envelope)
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

    pub fn shutdown(&self) {
        self.writer.shutdown();
    }
}
