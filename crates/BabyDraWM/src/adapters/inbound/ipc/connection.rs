use common::protocol::{abstract_addr, decode, encode, CodecError, Envelope, LineBuffer};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};

pub fn bind() -> io::Result<UnixListener> {
    let listener = UnixListener::bind_addr(&abstract_addr()?)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadResult {
    Messages(Vec<Envelope>),
    WouldBlock,
    Closed,
}

pub struct Connection {
    stream: UnixStream,
    buffer: LineBuffer,
    outbox: Vec<u8>,
}

impl Connection {
    pub fn new(stream: UnixStream) -> Self {
        let _ = stream.set_nonblocking(true);
        Self {
            stream,
            buffer: LineBuffer::new(),
            outbox: Vec::new(),
        }
    }

    pub fn read_available(&mut self) -> io::Result<ReadResult> {
        let mut chunk = [0u8; 4096];
        let mut closed = false;
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => {
                    closed = true;
                    break;
                }
                Ok(count) => {
                    self.buffer
                        .push(&chunk[..count])
                        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        let mut messages = Vec::new();
        while let Some(line) = self.buffer.take_line() {
            let envelope =
                decode(&line).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
            messages.push(envelope);
        }
        if !messages.is_empty() {
            return Ok(ReadResult::Messages(messages));
        }
        if closed {
            Ok(ReadResult::Closed)
        } else {
            Ok(ReadResult::WouldBlock)
        }
    }

    pub fn queue(&mut self, envelope: &Envelope) -> Result<(), CodecError> {
        let line = encode(envelope)?;
        self.outbox.extend_from_slice(&line);
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<bool> {
        while !self.outbox.is_empty() {
            match self.stream.write(&self.outbox) {
                Ok(0) => {
                    return Err(io::Error::new(
                        ErrorKind::WriteZero,
                        "bus connection closed while flushing",
                    ))
                }
                Ok(count) => {
                    let _ = self.outbox.drain(..count);
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(false),
                Err(error) => return Err(error),
            }
        }
        Ok(true)
    }

    pub fn has_outbox(&self) -> bool {
        !self.outbox.is_empty()
    }
}
