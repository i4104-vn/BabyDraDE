use super::{clients::accept_clients, flush::flush_peers, wm::wm_callback};
use crate::{
    adapters::inbound::compositor::app::state::CalloopData,
    adapters::inbound::ipc::{connection::bind, connection::Connection, BusSender, PeerId, Router},
};
use smithay::reexports::calloop::{
    generic::Generic,
    timer::{TimeoutAction, Timer},
    EventLoop, Interest, Mode, PostAction, RegistrationToken,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    io,
    os::{
        fd::{AsFd, BorrowedFd},
        unix::net::{UnixListener, UnixStream},
    },
    rc::Rc,
    time::{Duration, Instant},
};
pub(super) struct ClientSource {
    pub(super) stream: Rc<UnixStream>,
    pub(super) conn: Rc<RefCell<Connection>>,
}

impl AsFd for ClientSource {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.stream.as_fd()
    }
}

pub(super) struct WmSource {
    stream: Rc<UnixStream>,
    pub(super) conn: Rc<RefCell<Connection>>,
}

impl AsFd for WmSource {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.stream.as_fd()
    }
}

pub(super) struct Client {
    pub(super) token: RegistrationToken,
    pub(super) conn: Rc<RefCell<Connection>>,
    pub(super) stream: Rc<UnixStream>,
}

pub(crate) struct BusHost {
    pub(super) router: Router,
    pub(super) clients: HashMap<PeerId, Client>,
    pub(super) wm_id: PeerId,
    pub(super) wm: Option<(RegistrationToken, Rc<RefCell<Connection>>, Rc<UnixStream>)>,
    wm_pending: Option<(Rc<RefCell<Connection>>, Rc<UnixStream>)>,
    listener: Option<UnixListener>,
}

pub(crate) fn build() -> io::Result<(BusHost, BusSender)> {
    let listener = bind()?;

    let (router_end, wm_end) = UnixStream::pair()?;
    router_end.set_nonblocking(true)?;

    let mut router = Router::new();
    let wm_id = router.register_local("wm".into());

    let conn_stream = router_end.try_clone()?;
    let conn = Rc::new(RefCell::new(Connection::new(conn_stream)));
    let stream = Rc::new(router_end);
    let sender = BusSender::new(wm_end, "wm".into());

    Ok((
        BusHost {
            router,
            clients: HashMap::new(),
            wm_id,
            wm: None,
            wm_pending: Some((conn, stream)),
            listener: Some(listener),
        },
        sender,
    ))
}

pub(crate) fn init(
    event_loop: &mut EventLoop<'_, CalloopData>,
    data: &mut CalloopData,
) -> io::Result<()> {
    let handle = event_loop.handle();

    let listener = data
        .bus
        .listener
        .take()
        .ok_or_else(|| io::Error::other("protocol listener already registered"))?;
    let listener_weak = handle.downgrade();
    handle
        .insert_source(
            Generic::new(listener, Interest::READ, Mode::Level),
            move |_, source, data| {
                let Some(handle) = listener_weak.upgrade() else {
                    return Ok(PostAction::Continue);
                };
                accept_clients(&handle, source, data)
            },
        )
        .map_err(|error| io::Error::other(error.to_string()))?;

    let (wm_conn, wm_stream) = data
        .bus
        .wm_pending
        .take()
        .ok_or_else(|| io::Error::other("protocol wm endpoint already registered"))?;
    let wm_source = WmSource {
        stream: wm_stream.clone(),
        conn: wm_conn.clone(),
    };
    let wm_weak = handle.downgrade();
    let wm_id = data.bus.wm_id;
    let token = handle
        .insert_source(
            Generic::new(wm_source, Interest::BOTH, Mode::Edge),
            move |_, source, data| {
                let Some(handle) = wm_weak.upgrade() else {
                    return Ok(PostAction::Continue);
                };
                wm_callback(&handle, wm_id, source, data)
            },
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
    data.bus.wm = Some((token, wm_conn, wm_stream));

    handle
        .insert_source(Timer::immediate(), |_, _, data| {
            data.bus.router.tick(Instant::now());
            flush_peers(data);
            TimeoutAction::ToDuration(Duration::from_secs(1))
        })
        .map_err(|error| io::Error::other(error.to_string()))?;

    Ok(())
}
