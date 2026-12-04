use std::fmt::Debug;

use crate::{
    error::ImeError,
    model::{Charset, EngineId, EngineUpdate, KeyEvent, MethodId},
};

pub trait InputEngine: Debug + Send {
    fn id(&self) -> EngineId;

    fn display_name(&self) -> &'static str;

    fn process(&mut self, event: KeyEvent) -> EngineUpdate;

    fn reset(&mut self);

    fn set_surrounding_text(&mut self, _text: &str, _cursor: u32) {}

    fn select_method(&mut self, method: MethodId) -> Result<(), ImeError> {
        Err(ImeError::UnsupportedMethod {
            language: self.id(),
            method,
        })
    }

    fn active_method(&self) -> Option<MethodId> {
        None
    }

    fn select_charset(&mut self, charset: Charset) -> Result<(), ImeError> {
        Err(ImeError::UnsupportedCharset(charset))
    }

    fn active_charset(&self) -> Option<Charset> {
        None
    }
}
