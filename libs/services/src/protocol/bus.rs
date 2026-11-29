
use std::collections::HashMap;
use std::io::{self, ErrorKind, Write};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use common::protocol::writer::{lock, to_value, Writer, WRITE_TIMEOUT};
use common::protocol::{
    connect, encode, Control, Envelope, Incoming, Kind, MessageId, PeerName, Target,
};

use super::state::{await_welcome, reader_loop, with_self, BusState, Inbox, HANDSHAKE_TIMEOUT};

pub struct Bus {
    pub(crate) name: PeerName,
    pub(crate) writer: Writer,
    pub(crate) state: Arc<BusState>,
    pub(crate) reader: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for Bus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bus")
            .field("name", &self.name)
            .field(
                "reader_active",
                &self.reader.lock().is_ok_and(|guard| guard.is_some()),
            )
            .finish_non_exhaustive()
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl Bus {
    pub fn connect(name: &str) -> io::Result<Self> {
        let mut stream = connect()?;
        stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
        stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
        let hello = Envelope::new(
            0,
            Target::Router,
            Kind::Request,
            to_value(&Control::Hello {
                name: name.to_string(),
            })?,
        );
        let line = encode(&hello).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
        stream.write_all(&line)?;
        let (peers, early) = await_welcome(&mut stream)?;
        stream.set_read_timeout(None)?;
        let reader_stream = stream.try_clone()?;
        let state = Arc::new(BusState {
            name: name.to_string(),
            inbox: Inbox {
                messages: Mutex::new(early),
                wake: Condvar::new(),
            },
            peers: RwLock::new(with_self(name, peers)),
            pending: Mutex::new(HashMap::new()),
            stop: AtomicBool::new(false),
        });
        let reader_state = Arc::clone(&state);
        let reader = thread::Builder::new()
            .name(format!("bus-reader-{name}"))
            .spawn(move || reader_loop(reader_stream, reader_state))?;
        Ok(Self {
            name: name.to_string(),
            writer: Writer::new(stream),
            state,
            reader: Mutex::new(Some(reader)),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn emit(
        &self,
        id: MessageId,
        target: Target,
        kind: Kind,
        body: serde_json::Value,
    ) -> io::Result<MessageId> {
        let envelope = Envelope::new(id, target, kind, body);
        self.writer.write_frame(&envelope)?;
        Ok(id)
    }

    pub(crate) fn prune(&self, messages: &mut std::collections::VecDeque<Incoming>) {
        let now = Instant::now();
        let mut pending = lock(&self.state.pending);
        let expired: Vec<(MessageId, PeerName)> = pending
            .iter()
            .filter(|(_, entry)| entry.deadline <= now)
            .map(|(id, entry)| (*id, entry.target.clone()))
            .collect();
        for (id, target) in expired {
            pending.remove(&id);
            messages.push_back(Incoming::Timeout { id, target });
        }
    }

    pub fn shutdown(&self) {
        self.state
            .stop
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.writer.shutdown();
        self.state.inbox.wake.notify_all();
        if let Some(handle) = lock(&self.reader).take() {
            let _ = handle.join();
        }
    }
}
