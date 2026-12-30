#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcPeerState {
    AwaitingHello,
    Ready,
    Closing,
}

#[derive(Debug)]
pub enum PeerReadError {
    Closed,
    Failed(std::io::Error),
}

#[cfg(feature = "serde")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadResult {
    Messages(Vec<crate::protocol::Envelope>),
    WouldBlock,
    Closed,
}
