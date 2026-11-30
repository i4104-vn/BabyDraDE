mod telex_vni;
mod telex_vni_viqr;
mod vni_french;

pub(crate) fn telex_vni() -> crate::vi::preset::PresetEngine {
    telex_vni::engine()
}

pub(crate) fn telex_vni_viqr() -> crate::vi::preset::PresetEngine {
    telex_vni_viqr::engine()
}

pub(crate) fn vni_french() -> crate::vi::preset::PresetEngine {
    vni_french::engine()
}
