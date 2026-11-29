
const DEFAULTS: &[(&str, &str)] = &[
    ("QT_IM_MODULE", "fcitx"),
    ("SDL_IM_MODULE", "fcitx"),
    ("INPUT_METHOD", "fcitx"),
    ("XMODIFIERS", "@im=fcitx"),
];

pub(crate) fn export_defaults() {
    std::env::remove_var("GTK_IM_MODULE");

    for &(key, value) in DEFAULTS {
        if std::env::var_os(key).is_some() {
            continue;
        }
        std::env::set_var(key, value);
    }

    if std::env::var_os("QT_IM_MODULES").is_none() {
        std::env::set_var("QT_IM_MODULES", "wayland;fcitx");
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn inherited_gtk_im_module_is_removed() {
        let _guard = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        std::env::set_var("GTK_IM_MODULE", "fcitx");
        export_defaults();

        assert!(std::env::var_os("GTK_IM_MODULE").is_none());
    }

    #[test]
    fn qt_im_modules_prefers_wayland() {
        let _guard = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        std::env::remove_var("QT_IM_MODULES");
        export_defaults();

        assert_eq!(
            std::env::var("QT_IM_MODULES").expect("QT_IM_MODULES set"),
            "wayland;fcitx"
        );
    }
}
