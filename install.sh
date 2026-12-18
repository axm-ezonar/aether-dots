#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly REPO_DIR
readonly XDG_CFG="${XDG_CONFIG_HOME:-$HOME/.config}"
readonly XDG_BIN="$HOME/.local/bin"
readonly BACKUP_ROOT="$HOME/.config-backups"

log_ok()   { printf '[ok] %s\n' "$1"; }
log_warn() { printf '[warn] %s\n' "$1" >&2; }
log_err()  { printf '[err] %s\n' "$1" >&2; }

backup_existing() {
    local ts backup_dir target
    ts="$(date +%Y%m%d-%H%M%S)"
    backup_dir="$BACKUP_ROOT/pre-aether-$ts"
    mkdir -p "$backup_dir"

    for target in hypr quickshell/aether matugen kitty fish fastfetch btop gtk-3.0 gtk-4.0 qt5ct qt6ct starship.toml; do
        if [ -e "$XDG_CFG/$target" ] && [ ! -L "$XDG_CFG/$target" ]; then
            mkdir -p "$backup_dir/$(dirname "$target")"
            cp -a "$XDG_CFG/$target" "$backup_dir/$target"
        fi
    done
    log_ok "backup stored in $backup_dir"
}

link_entry() {
    local src="$1" dst="$2"
    mkdir -p "$(dirname "$dst")"
    if [ -L "$dst" ]; then
        rm -f "$dst"
    elif [ -e "$dst" ]; then
        rm -rf "$dst"
    fi
    ln -s "$src" "$dst"
}

build_native_assets() {
    local qsb_bin
    if command -v gcc >/dev/null 2>&1; then
        gcc -O2 -Wall -Wextra \
            "$REPO_DIR/quickshell/aether/tools/aether-vis.c" \
            -o "$REPO_DIR/quickshell/aether/tools/aether-vis" -lm
        log_ok "compiled aether-vis"
    else
        log_warn "gcc missing; skipping native audio visualizer build"
    fi

    qsb_bin="$(command -v qsb || echo /usr/lib/qt6/bin/qsb)"
    if [ -x "$qsb_bin" ]; then
        "$qsb_bin" --glsl "100 es,120,150" --hlsl 50 --msl 12 \
            -o "$REPO_DIR/quickshell/aether/shaders/wallpaper_transition.frag.qsb" \
            "$REPO_DIR/quickshell/aether/shaders/wallpaper_transition.frag"
        log_ok "compiled wallpaper transition shader"
    else
        log_warn "qsb missing; skipping shader compilation"
    fi
}

install_links() {
    chmod +x "$REPO_DIR/bin/aether" "$REPO_DIR/quickshell/aether/tools/"*.py
    mkdir -p "$XDG_BIN" "$XDG_CFG/quickshell"

    link_entry "$REPO_DIR/bin/aether" "$XDG_BIN/aether"
    link_entry "$REPO_DIR/quickshell/aether" "$XDG_CFG/quickshell/aether"
    link_entry "$REPO_DIR/hypr" "$XDG_CFG/hypr"
    link_entry "$REPO_DIR/matugen" "$XDG_CFG/matugen"
    link_entry "$REPO_DIR/kitty" "$XDG_CFG/kitty"
    link_entry "$REPO_DIR/starship/starship.toml" "$XDG_CFG/starship.toml"
    link_entry "$REPO_DIR/fastfetch" "$XDG_CFG/fastfetch"
    link_entry "$REPO_DIR/btop" "$XDG_CFG/btop"
    link_entry "$REPO_DIR/gtk-3.0" "$XDG_CFG/gtk-3.0"
    link_entry "$REPO_DIR/gtk-4.0" "$XDG_CFG/gtk-4.0"

    # Copy qt5ct/qt6ct base configs so runtime color_scheme_path edits stay outside git.
    for ver in qt5ct qt6ct; do
        if [ -L "$XDG_CFG/$ver" ]; then rm -f "$XDG_CFG/$ver"; fi
        mkdir -p "$XDG_CFG/$ver/colors"
        cp -f "$REPO_DIR/$ver/$ver.conf" "$XDG_CFG/$ver/$ver.conf"
    done

    mkdir -p "$XDG_CFG/fish"
    link_entry "$REPO_DIR/fish/config.fish" "$XDG_CFG/fish/config.fish"
    log_ok "symlinks installed under $XDG_CFG"
}

sync_runtime() {
    python3 "$XDG_CFG/quickshell/aether/tools/aether-config.py" sync >/dev/null
    python3 "$XDG_CFG/quickshell/aether/tools/aether-theme.py" apply >/dev/null
    python3 "$XDG_CFG/quickshell/aether/tools/aether-cursor.py" apply >/dev/null || true
    log_ok "config, palette, and cursor synced"

    if [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] && command -v hyprctl >/dev/null 2>&1; then
        hyprctl reload >/dev/null 2>&1 || log_warn "hyprctl reload returned non-zero"
        "$XDG_BIN/aether" reload
    fi
}

main() {
    backup_existing
    build_native_assets
    install_links
    sync_runtime
    log_ok "aether installation complete"
}

main "$@"
