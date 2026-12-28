#!/usr/bin/env bash
set -eu
. "$(dirname "$0")/common.sh"

BINARIES=(
    BabyDraWM
    BabyDraDE
    babydra-greeter
)

OLD_BINARIES=(
    BabyDra
    babydra-desktop
    babydra-topbar
    babydra-desktop-environment
    babydra-filedialog
)

remove_old_binary() {
    local bin="$1"
    local dir="$2"

    if [ ! -e "$dir/$bin" ] && [ ! -L "$dir/$bin" ]; then
        return
    fi

    if [ -w "$dir" ]; then
        rm -f "$dir/$bin"
    elif ! run_privileged rm -f "$dir/$bin"; then
        echo "[!] Could not remove obsolete binary: $dir/$bin" >&2
    fi
}

remove_old_binaries() {
    for bin in "${OLD_BINARIES[@]}"; do
        remove_old_binary "$bin" "$USER_BIN_DIR"
        for sdir in "${SYSTEM_BIN_DIRS[@]}"; do
            [ -d "$sdir" ] || continue
            remove_old_binary "$bin" "$sdir"
        done
        rm -f "$BABYDRADE_ROOT/target/release/$bin" "$BABYDRADE_ROOT/target/debug/$bin"
    done
}

step "Building BabyDraDE binaries (release)..."
cargo build --release --workspace

step "Removing obsolete BabyDraDE binaries..."
remove_old_binaries

step "Installing BabyDraDE binaries into system directories..."
mkdir -p "$USER_BIN_DIR"

for bin in "${BINARIES[@]}"; do
    src="$BABYDRADE_ROOT/target/release/$bin"
    if [ ! -f "$src" ]; then
        echo "[!] Built binary not found: $src" >&2
        exit 1
    fi

    installed=0
    for sdir in "${SYSTEM_BIN_DIRS[@]}"; do
        [ -d "$sdir" ] || continue
        if [ -w "$sdir" ]; then
            if install -m 0755 "$src" "$sdir/$bin" 2>/dev/null; then
                installed=1
            fi
        elif run_privileged install -m 0755 "$src" "$sdir/$bin" 2>/dev/null; then
            installed=1
        fi
    done

    install -m 0755 "$src" "$USER_BIN_DIR/$bin"
    if [ "$installed" -eq 0 ]; then
        echo "[*] $bin installed to $USER_BIN_DIR (no writable system bin directory)."
    fi
done

for sdir in "${SYSTEM_BIN_DIRS[@]}"; do
    if [ -d "$sdir" ] && [ -x "$sdir/BabyDraWM" ]; then
        if [ -w "$sdir" ]; then
            ln -sf BabyDraWM "$sdir/window-manager" 2>/dev/null || true
        else
            run_privileged ln -sf BabyDraWM "$sdir/window-manager" 2>/dev/null || true
        fi
    fi
done
if [ -x "$USER_BIN_DIR/BabyDraWM" ]; then
    ln -sf BabyDraWM "$USER_BIN_DIR/window-manager" 2>/dev/null || true
fi

step "Installing xdg-open shim..."
for sdir in "${SYSTEM_BIN_DIRS[@]}"; do
    if [ -d "$sdir" ] && [ -x "$sdir/BabyDraWM" ]; then
        if [ -w "$sdir" ]; then
            ln -sfn BabyDraWM "$sdir/xdg-open" 2>/dev/null || true
        else
            run_privileged ln -sfn BabyDraWM "$sdir/xdg-open" 2>/dev/null || true
        fi
    fi
done
if [ -x "$USER_BIN_DIR/BabyDraWM" ]; then
    ln -sfn BabyDraWM "$USER_BIN_DIR/xdg-open" 2>/dev/null || true
fi

