mod telex;
mod vni;

pub(crate) fn telex() -> crate::vi::preset::PresetEngine {
    telex::engine()
}

pub(crate) fn vni() -> crate::vi::preset::PresetEngine {
    vni::engine()
}
