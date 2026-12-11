use std::fs;
use std::path::PathBuf;

fn config_home() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|home| !home.is_empty())
        .map(|home| PathBuf::from(home).join(".config"))
}

pub fn render_settings_ini(content: &str, icon_theme: &str) -> String {
    let key_line = format!("gtk-icon-theme-name = {icon_theme}");
    let mut lines: Vec<String> = content.lines().map(ToString::to_string).collect();
    for line in lines.iter_mut() {
        if line.trim_start().starts_with("gtk-icon-theme-name") {
            *line = key_line.clone();
            return format!("{}\n", lines.join("\n"));
        }
    }
    if let Some(pos) = lines
        .iter()
        .position(|line| line.trim().eq_ignore_ascii_case("[Settings]"))
    {
        lines.insert(pos + 1, key_line);
    } else {
        lines.insert(0, "[Settings]".to_string());
        lines.insert(1, key_line);
    }
    format!("{}\n", lines.join("\n"))
}

fn write_settings_ini(path: &std::path::Path, icon_theme: &str) -> bool {
    let content = fs::read_to_string(path).unwrap_or_default();
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    fs::write(path, render_settings_ini(&content, icon_theme)).is_ok()
}

/// Persist `gtk-icon-theme-name` to the GTK 3 and GTK 4 user settings files.
pub fn set_gtk_icon_theme(name: &str) -> bool {
    let Some(config_home) = config_home() else {
        return false;
    };
    let gtk4_ok = write_settings_ini(&config_home.join("gtk-4.0").join("settings.ini"), name);
    let gtk3_ok = write_settings_ini(&config_home.join("gtk-3.0").join("settings.ini"), name);
    gtk4_ok && gtk3_ok
}

#[cfg(test)]
mod tests {
    use super::render_settings_ini;

    #[test]
    fn replaces_existing_icon_theme_key() {
        let input = "[Settings]\ngtk-theme-name = Adwaita\ngtk-icon-theme-name = Adwaita\n";
        let out = render_settings_ini(input, "Fluent-dark");
        assert!(out.contains("gtk-icon-theme-name = Fluent-dark\n"));
        assert!(!out.contains("gtk-icon-theme-name = Adwaita"));
        assert!(out.contains("gtk-theme-name = Adwaita\n"));
    }

    #[test]
    fn inserts_key_under_settings_section() {
        let input = "[Settings]\ngtk-theme-name = Adwaita\n";
        let out = render_settings_ini(input, "Fluent");
        assert!(out.contains("[Settings]\ngtk-icon-theme-name = Fluent\n"));
    }

    #[test]
    fn creates_section_when_missing() {
        let out = render_settings_ini("", "Fluent");
        assert_eq!(out, "[Settings]\ngtk-icon-theme-name = Fluent\n");
    }
}
