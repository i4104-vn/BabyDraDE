
use std::fmt;

use serde::Serialize;

use super::{Envelope, PROTOCOL_VERSION};

pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;

pub(crate) const MAX_FRAME_BYTES: usize = MAX_MESSAGE_BYTES + 1;

pub fn encode<T: Serialize>(envelope: &T) -> Result<Vec<u8>, CodecError> {
    let mut bytes =
        serde_json::to_vec(envelope).map_err(|error| CodecError::InvalidJson(error.to_string()))?;
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(CodecError::TooLarge {
            size: bytes.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn decode(line: &[u8]) -> Result<Envelope, CodecError> {
    if line.len() > MAX_MESSAGE_BYTES {
        return Err(CodecError::TooLarge {
            size: line.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    let envelope: Envelope =
        serde_json::from_slice(line).map_err(|error| CodecError::InvalidJson(error.to_string()))?;
    if !envelope.is_current() {
        return Err(CodecError::UnsupportedVersion {
            found: envelope.version,
            expected: PROTOCOL_VERSION,
        });
    }
    Ok(envelope)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecError {
    InvalidJson(String),
    Io(String),
    UnsupportedVersion {
        found: u16,
        expected: u16,
    },
    TooLarge {
        size: usize,
        limit: usize,
    },
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(message) => write!(f, "invalid protocol JSON: {message}"),
            Self::Io(message) => write!(f, "protocol transport error: {message}"),
            Self::UnsupportedVersion { found, expected } => {
                write!(f, "protocol version {found} (expected {expected})")
            }
            Self::TooLarge { size, limit } => write!(
                f,
                "protocol message too large: {size} bytes (limit {limit})"
            ),
        }
    }
}

impl std::error::Error for CodecError {}

#[derive(Debug, Default)]
pub struct LineBuffer {
    pending: Vec<u8>,
    discarding: bool,
}

impl LineBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) -> Result<(), CodecError> {
        let mut rest = bytes;
        let mut result = Ok(());

        while !rest.is_empty() {
            if self.discarding {
                match rest.iter().position(|byte| *byte == b'\n') {
                    Some(end) => {
                        self.discarding = false;
                        rest = &rest[end + 1..];
                    }
                    None => return result,
                }
                continue;
            }

            let (chunk, tail) = match rest.iter().position(|byte| *byte == b'\n') {
                Some(end) => (&rest[..=end], &rest[end + 1..]),
                None => (rest, &[][..]),
            };
            let size = self.pending.len().saturating_add(chunk.len());
            if size > MAX_FRAME_BYTES {
                result = Err(CodecError::TooLarge {
                    size,
                    limit: MAX_FRAME_BYTES,
                });
                if chunk.last() == Some(&b'\n') {
                    if !self.pending.contains(&b'\n') {
                        self.pending.clear();
                    }
                    rest = tail;
                    continue;
                }
                self.discarding = true;
                return result;
            }
            self.pending.extend_from_slice(chunk);
            rest = tail;
        }
        result
    }

    pub fn take_line(&mut self) -> Option<Vec<u8>> {
        let end = self.pending.iter().position(|byte| *byte == b'\n')?;
        let mut line: Vec<u8> = self.pending.drain(..=end).collect();
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        Some(line)
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Kind, Target};

    #[test]
    fn round_trips_a_current_envelope() {
        let envelope = Envelope::new(7, Target::Broadcast, Kind::Event, serde_json::json!(42));
        let line = encode(&envelope).expect("encoded");
        assert_eq!(decode(&line).expect("decoded"), envelope);
    }

    #[test]
    fn rejects_malformed_json() {
        assert!(matches!(
            decode(b"{not json"),
            Err(CodecError::InvalidJson(_))
        ));
    }

    #[test]
    fn rejects_an_oversized_line() {
        let line = vec![b'x'; MAX_MESSAGE_BYTES + 1];
        assert!(matches!(decode(&line), Err(CodecError::TooLarge { .. })));
    }

    #[test]
    fn rejects_a_wrong_protocol_version() {
        let mut envelope = Envelope::new(1, Target::Router, Kind::Request, serde_json::json!({}));
        envelope.version = PROTOCOL_VERSION + 1;
        let line = encode(&envelope).expect("encoded");
        assert!(matches!(
            decode(&line),
            Err(CodecError::UnsupportedVersion { .. })
        ));
    }

    #[test]
    fn holds_a_partial_line_until_it_is_complete() {
        let mut buffer = LineBuffer::new();
        assert_eq!(buffer.push(b"{\"id\": 1"), Ok(()));
        assert_eq!(buffer.take_line(), None);
        assert_eq!(buffer.push(b"}\n"), Ok(()));
        assert_eq!(buffer.take_line(), Some(b"{\"id\": 1}".to_vec()));
    }

    #[test]
    fn splits_several_lines_from_one_chunk() {
        let mut buffer = LineBuffer::new();
        assert_eq!(buffer.push(b"first\nsecond\nthird\n"), Ok(()));
        assert_eq!(buffer.take_line(), Some(b"first".to_vec()));
        assert_eq!(buffer.take_line(), Some(b"second".to_vec()));
        assert_eq!(buffer.take_line(), Some(b"third".to_vec()));
        assert_eq!(buffer.take_line(), None);
    }

    #[test]
    fn rejects_an_oversized_chunk() {
        let mut buffer = LineBuffer::new();
        let chunk = vec![b'x'; MAX_FRAME_BYTES + 1];
        assert!(matches!(
            buffer.push(&chunk),
            Err(CodecError::TooLarge { .. })
        ));
    }

    #[test]
    fn keeps_buffered_line_after_an_oversized_chunk() {
        let mut buffer = LineBuffer::new();
        let _ = buffer.push(b"ok\n");
        let chunk = vec![b'x'; MAX_FRAME_BYTES];
        let _ = buffer.push(&chunk);
        assert_eq!(buffer.take_line(), Some(b"ok".to_vec()));
    }

    #[test]
    fn resynchronises_after_an_oversized_unterminated_frame() {
        let mut buffer = LineBuffer::new();
        let oversized = vec![b'x'; MAX_FRAME_BYTES + 1];
        assert!(matches!(
            buffer.push(&oversized),
            Err(CodecError::TooLarge { .. })
        ));
        assert_eq!(buffer.push(b"\n"), Ok(()));
        assert_eq!(buffer.take_line(), None);
        assert_eq!(buffer.push(b"next\n"), Ok(()));
        assert_eq!(buffer.take_line(), Some(b"next".to_vec()));
    }

    #[test]
    fn terminator_after_a_full_buffer_does_not_stall_the_stream() {
        let mut buffer = LineBuffer::new();
        let full = vec![b'x'; MAX_FRAME_BYTES];
        assert_eq!(buffer.push(&full), Ok(()));
        assert!(matches!(
            buffer.push(b"\n"),
            Err(CodecError::TooLarge { .. })
        ));
        assert_eq!(buffer.push(b"good\n"), Ok(()));
        assert_eq!(buffer.take_line(), Some(b"good".to_vec()));
    }

    #[test]
    fn resynchronises_when_an_oversized_frame_arrives_with_its_newline() {
        let mut buffer = LineBuffer::new();
        let mut oversized = vec![b'x'; MAX_MESSAGE_BYTES + 1];
        oversized.push(b'\n');
        assert!(matches!(
            buffer.push(&oversized),
            Err(CodecError::TooLarge { .. })
        ));
        assert_eq!(buffer.push(b"good\n"), Ok(()));
        assert_eq!(buffer.take_line(), Some(b"good".to_vec()));
    }
}
