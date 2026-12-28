use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tracing::{info, warn};
use tracing_subscriber::fmt::writer::MakeWriterExt;

pub(crate) fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let log_dir = services::config::get_logs_dir();
    let file_writer = std::fs::create_dir_all(&log_dir).ok().and_then(|_| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_dir.join("window-manager.log"))
            .ok()
    });

    let subscriber = tracing_subscriber::fmt().with_env_filter(filter);
    match file_writer {
        Some(file) => {
            let _ = subscriber.with_writer(std::io::stdout.and(file)).try_init();
        }
        None => {
            let _ = subscriber.try_init();
        }
    }
}

pub(crate) fn ensure_runtime_dir() {
    if std::env::var_os("XDG_RUNTIME_DIR").is_none() {
        let uid = std::env::var("UID")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_else(|_| "1000".into());
        let fallback =
            std::env::temp_dir().join(format!("{}-runtime-{uid}", common::BABYDRA_WM_ID));
        if let Err(err) = std::fs::create_dir_all(&fallback) {
            warn!("cannot create runtime dir {}: {err}", fallback.display());
        }

        #[cfg(unix)]
        {
            let _ = std::fs::set_permissions(&fallback, std::fs::Permissions::from_mode(0o700));
        }

        std::env::set_var("XDG_RUNTIME_DIR", &fallback);
        info!("XDG_RUNTIME_DIR not set; using fallback: {:?}", fallback);
    }
}

pub(crate) fn export_toolkit_env() {
    std::env::set_var("ELECTRON_OZONE_PLATFORM_HINT", "auto");
    std::env::set_var("MOZ_ENABLE_WAYLAND", "1");
    std::env::set_var("QT_QPA_PLATFORM", "wayland;xcb");
    std::env::set_var("GDK_BACKEND", "wayland,x11,*");
    std::env::set_var("XDG_CURRENT_DESKTOP", common::BABYDRA_WM_DISPLAY_NAME);
    std::env::set_var("XDG_SESSION_DESKTOP", common::BABYDRA_WM_DISPLAY_NAME);
    std::env::set_var("XDG_SESSION_TYPE", "wayland");
    export_local_bin();

    std::env::remove_var("GTK_IM_MODULE");
    std::env::remove_var("QT_IM_MODULE");
    std::env::remove_var("QT_IM_MODULES");
    std::env::remove_var("SDL_IM_MODULE");
    std::env::remove_var("INPUT_METHOD");
    std::env::remove_var("XMODIFIERS");
}

fn export_local_bin() {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let local = home.join(".local/bin");
    let current = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<std::path::PathBuf> = std::env::split_paths(&current).collect();
    if paths.contains(&local) {
        return;
    }
    paths.insert(0, local);
    if let Ok(value) = std::env::join_paths(paths) {
        std::env::set_var("PATH", value);
    }
}

pub(crate) fn export_wayland_display(socket_name: &OsStr) {
    std::env::set_var("WAYLAND_DISPLAY", socket_name);
    import_user_environment();
}

fn import_user_environment() {
    let mut args = vec!["--user", "import-environment", "WAYLAND_DISPLAY"];
    if std::env::var_os("DISPLAY").is_some() {
        args.push("DISPLAY");
    }
    if let Err(err) = std::process::Command::new("systemctl").args(&args).status() {
        warn!("cannot import session environment into systemd user manager: {err}");
    }
}

pub(crate) fn init_gtk() {
    match gtk4::init() {
        Ok(()) => info!("GTK4 initialized."),
        Err(err) => warn!(
            concat!(
                "GTK4 initialization failed: {}; ",
                "app icons and GTK-based rendering will be unavailable.",
            ),
            err,
        ),
    }
}
