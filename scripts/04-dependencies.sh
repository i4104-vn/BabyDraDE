#!/usr/bin/env bash
set -eu
. "$(dirname "$0")/common.sh"

FORCE_INSTALL_DEPS="${FORCE_INSTALL_DEPS:-0}"
SKIP_DEPS="${SKIP_DEPS:-0}"

require_arch() {
    if ! command -v pacman >/dev/null 2>&1; then
        echo "[!] BabyDraDE installation currently supports Arch Linux (and pacman-based derivatives) only." >&2
        echo "[!] Please install the build dependencies manually and re-run with --skip-deps." >&2
        exit 1
    fi
}

check_missing_deps() {
    MISSING_DEPS=()

    if ! command -v cargo >/dev/null 2>&1; then
        MISSING_DEPS+=("cargo (Rust toolchain)")
    fi

    if ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1 && ! command -v clang >/dev/null 2>&1; then
        MISSING_DEPS+=("C/C++ compiler (gcc or clang)")
    fi

    if ! command -v wl-copy >/dev/null 2>&1; then
        MISSING_DEPS+=("wl-clipboard (wl-copy / wl-paste)")
    fi

    if ! command -v pkg-config >/dev/null 2>&1 && ! command -v pkgconf >/dev/null 2>&1; then
        MISSING_DEPS+=("pkg-config / pkgconf")
    else
        local modules=(
            "wayland-server"
            "wayland-client"
            "wayland-protocols"
            "xkbcommon"
            "libudev"
            "libinput"
            "libseat"
            "libdrm"
            "gbm"
            "egl"
            "glesv2"
            "gtk4"
            "gtk4-layer-shell-0"
        )
        for mod in "${modules[@]}"; do
            if ! pkg-config --exists "$mod" 2>/dev/null; then
                MISSING_DEPS+=("pkg-config module: $mod")
            fi
        done
    fi

    # The file dialog shown to other apps goes through the XDG portal; the
    # gtk backend is the one BabyDraDE routes portal requests to (08-portal.sh).
    if [ ! -x /usr/lib/xdg-desktop-portal ]; then
        MISSING_DEPS+=("xdg-desktop-portal (portal frontend)")
    fi
    if [ ! -x /usr/lib/xdg-desktop-portal-gtk ]; then
        MISSING_DEPS+=("xdg-desktop-portal-gtk (portal file chooser backend)")
    fi
}

install_packages() {
    step "Installing required packages with pacman..."
    local pkgs=(
        base-devel pkgconf clang rust wayland wayland-protocols
        libxkbcommon systemd-libs libinput seatd libdrm mesa gtk4
        gtk4-layer-shell pipewire pipewire-pulse wireplumber wl-clipboard gnome-keyring
        xdg-desktop-portal xdg-desktop-portal-gtk
    )
    run_privileged pacman -S --needed --noconfirm "${pkgs[@]}"
}

# Login-manager packages are installed independently of the build toolchain so a
# missing package never aborts the rest of the setup. `acl` is needed to let the
# greeter read the user's .babydra config before login.
install_login_manager_packages() {
    local login_packages=(greetd cage iio-sensor-proxy acl)
    step "Installing ${login_packages[*]} (login screen session)..."
    if run_privileged pacman -S --needed --noconfirm "${login_packages[@]}"; then
        echo "[✓] ${login_packages[*]} installed."
    else
        echo "[!] Could not install ${login_packages[*]} via pacman." >&2
    fi
}

# CAVA feeds the real spectrum levels of the island music visualizer. It is a
# runtime-only dependency (the visualizer falls back to a simulated animation
# without it), so it is installed independently and a failure never aborts the
# rest of the setup.
install_cava() {
    if command -v cava >/dev/null 2>&1; then
        echo "[✓] cava already installed; skipping."
        return 0
    fi
    step "Installing cava (island music visualizer)..."
    if run_privileged pacman -S --needed --noconfirm cava; then
        echo "[✓] cava installed."
    else
        echo "[!] Could not install cava via pacman; the island music visualizer will use the fallback animation." >&2
        echo "[!] Install it manually with: pacman -S cava" >&2
    fi
}

setup_keyring_pam() {
    step "Configuring PAM for automatic GNOME Keyring unlock..."
    local auth_line='auth       optional    pam_gnome_keyring.so'
    local session_line='session    optional    pam_gnome_keyring.so'
    local pam_file tmp
    for pam_file in /etc/pam.d/greetd /etc/pam.d/login; do
        [ -f "$pam_file" ] || continue
        if grep -q 'pam_gnome_keyring' "$pam_file"; then
            continue
        fi
        tmp="$(mktemp)"
        awk -v auth="$auth_line" -v sess="$session_line" '
            /^auth[[:space:]]/ && /system-local-login|pam_unix\.so/ && !auth_done { print; print auth; auth_done = 1; next }
            /^session[[:space:]]/ && /system-local-login|pam_unix\.so/ && !sess_done { print; print sess; sess_done = 1; next }
            { print }
            END { if (!auth_done) print auth; if (!sess_done) print sess }
        ' "$pam_file" > "$tmp"
        if run_privileged install -m 644 "$tmp" "$pam_file"; then
            echo "[✓] $pam_file: pam_gnome_keyring configured."
        else
            echo "[!] Could not update $pam_file for pam_gnome_keyring." >&2
        fi
        rm -f "$tmp"
    done
    if [ -f /usr/share/dbus-1/services/org.kde.secretservicecompat.service ]; then
        echo "[!] KWallet's Secret Service provider is also present; remove kwallet or disable org.kde.secretservicecompat.service so gnome-keyring is the sole provider." >&2
    fi
}

if [ "$SKIP_DEPS" -eq 0 ]; then
    require_arch
    check_missing_deps

    if [ "${#MISSING_DEPS[@]}" -gt 0 ] || [ "$FORCE_INSTALL_DEPS" -eq 1 ]; then
        if [ "${#MISSING_DEPS[@]}" -gt 0 ]; then
            echo "[!] Missing ${#MISSING_DEPS[@]} required dependencies to build:"
            for dep in "${MISSING_DEPS[@]}"; do
                echo "    - $dep"
            done
        else
            echo "[*] Dependency installation option (--install-deps) is enabled."
        fi

        install_packages

        if [ -n "${HOME:-}" ] && [ -f "$HOME/.cargo/env" ]; then
            # shellcheck source=/dev/null
            . "$HOME/.cargo/env"
        fi

        check_missing_deps
        if [ "${#MISSING_DEPS[@]}" -gt 0 ]; then
            echo "[!] Warning: Some dependencies are still unsatisfied:"
            for dep in "${MISSING_DEPS[@]}"; do
                echo "    - $dep"
            done
            echo "[*] If build fails, please verify and install the packages manually."
        else
            echo "[✓] All dependencies have been installed and verified."
        fi
    else
        echo "[✓] All required build dependencies are already satisfied."
    fi

    install_login_manager_packages
    install_cava
    setup_keyring_pam
fi
