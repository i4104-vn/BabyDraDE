mod microsoft;
mod telex2;
mod telex_w;
mod viqr;

pub(crate) fn microsoft() -> crate::vi::preset::PresetEngine {
    microsoft::engine()
}

pub(crate) fn telex2() -> crate::vi::preset::PresetEngine {
    telex2::engine()
}

pub(crate) fn telex_w() -> crate::vi::preset::PresetEngine {
    telex_w::engine()
}

pub(crate) fn viqr() -> crate::vi::preset::PresetEngine {
    viqr::engine()
}
