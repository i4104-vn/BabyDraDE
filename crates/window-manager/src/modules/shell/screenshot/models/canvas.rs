
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) struct LayerCache {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) scale: i32,
    pub(crate) surface: cairo::ImageSurface,
}

pub(crate) type SharedCache = Rc<RefCell<Option<LayerCache>>>;
