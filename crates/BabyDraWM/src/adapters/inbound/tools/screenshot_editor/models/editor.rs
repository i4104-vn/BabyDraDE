use crate::domain::screenshot_editor::EditorSession;
use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

pub(crate) struct LayerCache {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) scale: i32,
    pub(crate) surface: cairo::ImageSurface,
}

pub(crate) type SharedCache = Rc<RefCell<Option<LayerCache>>>;

pub(crate) struct EditorState {
    pub(crate) bg_pixbuf: gdk_pixbuf::Pixbuf,
    pub(crate) session: EditorSession,
}

impl EditorState {
    pub(crate) fn new(pixbuf: gdk_pixbuf::Pixbuf) -> Self {
        Self {
            bg_pixbuf: pixbuf,
            session: EditorSession::new(),
        }
    }
}

impl Deref for EditorState {
    type Target = EditorSession;

    fn deref(&self) -> &Self::Target {
        &self.session
    }
}

impl DerefMut for EditorState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.session
    }
}
