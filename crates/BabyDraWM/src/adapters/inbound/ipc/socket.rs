use common::protocol::abstract_addr;
use std::io;
use std::os::unix::net::UnixListener;

pub fn bind() -> io::Result<UnixListener> {
    let listener = UnixListener::bind_addr(&abstract_addr()?)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}
