
use std::fmt;

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 2;

pub type MessageId = u64;
pub type PeerId = u64;
pub type PeerName = String;
pub type Topic = String;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Peer(PeerName),
    Topic(Topic),
    Broadcast,
    Router,
}

impl From<&str> for Target {
    fn from(name: &str) -> Self {
        Self::Peer(name.to_string())
    }
}

impl From<String> for Target {
    fn from(name: String) -> Self {
        Self::Peer(name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Request,
    Response,
    Event,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BusErrorCode {
    NameTaken,
    PeerUnavailable,
    Timeout,
    InvalidPayload,
    InvalidTarget,
    TooLarge,
    Disconnected,
}

impl BusErrorCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NameTaken => "peer name already taken",
            Self::PeerUnavailable => "peer unavailable",
            Self::Timeout => "request timed out",
            Self::InvalidPayload => "invalid payload",
            Self::InvalidTarget => "invalid target",
            Self::TooLarge => "message too large",
            Self::Disconnected => "disconnected",
        }
    }
}

impl fmt::Display for BusErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BusError {
    pub code: BusErrorCode,
    pub message: String,
}

impl BusError {
    pub fn new(code: BusErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for BusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for BusError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    Hello {
        name: PeerName,
    },
    Welcome {
        name: PeerName,
        peers: Vec<PeerName>,
    },
    Subscribe {
        topic: Topic,
    },
    Unsubscribe {
        topic: Topic,
    },
    PeerJoined {
        name: PeerName,
    },
    PeerLeft {
        name: PeerName,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub version: u16,
    pub id: MessageId,
    pub source: PeerName,
    pub target: Target,
    pub kind: Kind,
    pub retained: bool,
    pub ttl_ms: Option<u64>,
    pub payload: serde_json::Value,
}

impl Envelope {
    pub fn new(id: MessageId, target: Target, kind: Kind, payload: serde_json::Value) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            id,
            source: String::new(),
            target,
            kind,
            retained: false,
            ttl_ms: None,
            payload,
        }
    }

    pub fn is_current(&self) -> bool {
        self.version == PROTOCOL_VERSION
    }

    pub fn control(&self) -> Option<Control> {
        serde_json::from_value(self.payload.clone()).ok()
    }

    pub fn bus_error(&self) -> Option<BusError> {
        serde_json::from_value(self.payload.clone()).ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub source: PeerName,
    pub kind: Kind,
    pub retained: bool,
    pub topic: Option<Topic>,
    pub body: serde_json::Value,
}

impl Message {
    pub fn from_envelope(envelope: Envelope) -> Self {
        let topic = match &envelope.target {
            Target::Topic(topic) => Some(topic.clone()),
            _ => None,
        };
        Self {
            id: envelope.id,
            source: envelope.source,
            kind: envelope.kind,
            retained: envelope.retained,
            topic,
            body: envelope.payload,
        }
    }

    pub fn decode<T: serde::de::DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_value(self.body.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Incoming {
    Request(Message),
    Response(Message),
    Event(Message),
    Timeout {
        id: MessageId,
        target: PeerName,
    },
    Error(BusError),
    Disconnected,
}
