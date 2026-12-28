#!/usr/bin/env bash
set -eu
. "$(dirname "$0")/common.sh"

PORTALS_CONF_TMP=""

prepare_portals_conf() {
    PORTALS_CONF_TMP="$(mktemp)"
    cat > "$PORTALS_CONF_TMP" <<'EOF'
[preferred]
default=gtk;*
org.freedesktop.impl.portal.FileChooser=gtk
EOF
}

user_config_home() {
    if [ -n "${XDG_CONFIG_HOME:-}" ]; then
        echo "$XDG_CONFIG_HOME"
    elif [ -n "${HOME:-}" ]; then
        echo "$HOME/.config"
    else
        echo ""
    fi
}

user_data_home() {
    if [ -n "${XDG_DATA_HOME:-}" ]; then
        echo "$XDG_DATA_HOME"
    elif [ -n "${HOME:-}" ]; then
        echo "$HOME/.local/share"
    else
        echo ""
    fi
}

install_portals_conf() {
    local dest="$1"
    local privileged="$2"
    local dir
    dir="$(dirname "$dest")"

    if [ "$privileged" -eq 1 ]; then
        if run_privileged mkdir -p "$dir" 2>/dev/null \
            && run_privileged install -m 0644 "$PORTALS_CONF_TMP" "$dest" 2>/dev/null; then
            echo "[✓] $dest: portal routing configured (gtk backend)."
        else
            echo "[!] Could not write $dest (sudo/doas unavailable?); the user portals.conf above still applies for this account." >&2
        fi
    else
        mkdir -p "$dir"
        install -m 0644 "$PORTALS_CONF_TMP" "$dest"
        echo "[✓] $dest: portal routing configured (gtk backend)."
    fi
}

remove_stale_file() {
    local file="$1"

    [ -f "$file" ] || return 0
    if [ -w "$file" ]; then
        rm -f "$file" && echo "[✓] Removed stale portal file: $file"
    elif run_privileged rm -f "$file" 2>/dev/null; then
        echo "[✓] Removed stale portal file: $file"
    else
        echo "[!] Could not remove stale portal file: $file" >&2
    fi
}

remove_stale_babydra_backend() {
    step "Removing obsolete babydra portal backend registration..."

    # Only drop the registration files of the defunct babydra backend; the
    # binary itself is removed by 06-build-install.sh as an old binary.
    remove_stale_file "/usr/share/xdg-desktop-portal/portals/babydra.portal"
    remove_stale_file "/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.babydra.service"

    local data_home
    data_home="$(user_data_home)"
    if [ -n "$data_home" ]; then
        remove_stale_file "$data_home/xdg-desktop-portal/portals/babydra.portal"
        remove_stale_file "$data_home/dbus-1/services/org.freedesktop.impl.portal.desktop.babydra.service"
    fi
}

verify_portal_packages() {
    local missing=0
    local bin

    for bin in /usr/lib/xdg-desktop-portal /usr/lib/xdg-desktop-portal-gtk; do
        if [ ! -x "$bin" ]; then
            echo "[!] Missing portal backend binary: $bin" >&2
            missing=1
        fi
    done
    if [ ! -f /usr/share/xdg-desktop-portal/portals/gtk.portal ]; then
        echo "[!] Missing /usr/share/xdg-desktop-portal/portals/gtk.portal" >&2
        missing=1
    fi

    if [ "$missing" -eq 1 ]; then
        echo "[!] File dialogs through the XDG portal will not work until the portal packages are installed." >&2
        echo "[!] Install them with: pacman -S xdg-desktop-portal xdg-desktop-portal-gtk (or re-run install.sh without --skip-deps)." >&2
    else
        echo "[✓] xdg-desktop-portal and the gtk backend are installed."
    fi
}

restart_portal_service() {
    if ! command -v systemctl >/dev/null 2>&1; then
        return 0
    fi
    if ! systemctl --user show-environment >/dev/null 2>&1; then
        echo "[*] systemd --user is not reachable now; the portal picks up the new routing on next login."
        return 0
    fi

    if [ -n "${XDG_CURRENT_DESKTOP:-}" ]; then
        systemctl --user import-environment XDG_CURRENT_DESKTOP >/dev/null 2>&1 || true
    fi
    if systemctl --user try-restart xdg-desktop-portal.service >/dev/null 2>&1; then
        echo "[✓] xdg-desktop-portal restarted with the new routing."
    else
        echo "[!] Could not restart xdg-desktop-portal.service now; it will reload the config on next login." >&2
    fi
}

step "Configuring XDG desktop portal (file dialog backend)..."
prepare_portals_conf

config_home="$(user_config_home)"
if [ -n "$config_home" ]; then
    for name in portals.conf labwc-portals.conf; do
        install_portals_conf "$config_home/xdg-desktop-portal/$name" 0
    done
else
    echo "[!] Skipping user portals.conf: HOME and XDG_CONFIG_HOME are unset." >&2
fi

for name in portals.conf labwc-portals.conf; do
    install_portals_conf "/etc/xdg/xdg-desktop-portal/$name" 1
done

remove_stale_babydra_backend
verify_portal_packages
restart_portal_service

rm -f "$PORTALS_CONF_TMP"
echo "[✓] XDG portal file dialog routing configured."
