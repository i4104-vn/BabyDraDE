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
