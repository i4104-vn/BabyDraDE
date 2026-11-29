
use std::fmt;
use std::sync::Mutex;

use common::protocol::{Request, Response};
use common::{ShortcutBinding, ShortcutTarget};

use super::super::transport::{
    await_response, ensure_bus, into_ack, into_entries, into_removal, io_error, lock_state,
    valid_owner, ClientState, WM_PEER,
};
use super::error::ShortcutError;
use super::snapshot::entries_for_owner;

pub struct ShortcutClient {
    owner: String,
    state: Mutex<ClientState>,
    recv_gate: Mutex<()>,
}

impl fmt::Debug for ShortcutClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShortcutClient")
            .field("owner", &self.owner)
            .finish_non_exhaustive()
    }
}

impl Clone for ShortcutClient {
    fn clone(&self) -> Self {
        Self::new(&self.owner)
    }
}

impl ShortcutClient {
    pub fn new(owner: &str) -> Self {
        Self {
            owner: owner.to_string(),
            state: Mutex::new(ClientState::default()),
            recv_gate: Mutex::new(()),
        }
    }

    pub fn register(&self, binding: ShortcutBinding) -> Result<(), ShortcutError> {
        if !valid_owner(&self.owner) {
            return Err(ShortcutError::InvalidOwner);
        }
        let request = Request::ShortcutRegister {
            owner: self.owner.clone(),
            binding,
        };
        into_ack(self.exchange(&request)?)
    }

    pub fn bind(&self, id: &str, combo: &str, target: ShortcutTarget) -> Result<(), ShortcutError> {
        self.register(ShortcutBinding {
            id: id.to_string(),
            combo: combo.to_string(),
            target,
            enabled: true,
        })
    }

    pub fn unregister(&self, id: &str) -> Result<bool, ShortcutError> {
        if !valid_owner(&self.owner) {
            return Err(ShortcutError::InvalidOwner);
        }
        let request = Request::ShortcutUnregister {
            owner: self.owner.clone(),
            id: id.to_string(),
        };
        into_removal(self.exchange(&request)?)
    }

    pub fn clear(&self) -> Result<(), ShortcutError> {
        if !valid_owner(&self.owner) {
            return Err(ShortcutError::InvalidOwner);
        }
        let bindings = entries_for_owner(
            into_entries(self.exchange(&Request::ShortcutList)?)?,
            &self.owner,
        );
        for binding in bindings {
            self.unregister(&binding.id)?;
        }
        Ok(())
    }

    pub fn bindings(&self) -> Vec<ShortcutBinding> {
        match self.exchange(&Request::ShortcutList).and_then(into_entries) {
            Ok(entries) => entries_for_owner(entries, &self.owner),
            Err(error) => {
                tracing::warn!("cannot list shortcuts for {}: {error}", self.owner);
                Vec::new()
            }
        }
    }

    fn exchange(&self, request: &Request) -> Result<Response, ShortcutError> {
        let _wait_guard = self.recv_gate.lock().unwrap_or_else(|err| {
            tracing::warn!("shortcut receive gate poisoned; recovering");
            err.into_inner()
        });

        let (bus, id, mut deferred) = {
            let mut state = lock_state(&self.state);
            let bus = ensure_bus(&mut state)?;
            let id = bus.request(WM_PEER, request).map_err(io_error)?;
            (bus, id, std::mem::take(&mut state.deferred))
        };
        let result = await_response(&bus, &mut deferred, id);
        lock_state(&self.state).deferred.extend(deferred);
        result
    }
}
