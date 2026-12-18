#!/usr/bin/env bash
set -euo pipefail

REPO_URL="https://github.com/axm-ezonar/aether-dots.git"
DOTS_DIR="${AETHER_DOTS_DIR:-$HOME/aether-dots}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
LOCAL_BIN="$HOME/.local/bin"
BACKUP_DIR="$HOME/.config-backups/pre-aether-$(date +%Y%m%d-%H%M%S)"

log_ok()   { printf '[ok] %s\n' "$1"; }
log_warn() { printf '[warn] %s\n' "$1"; }
log_err()  { printf '[err] %s\n' "$1" >&2; }

ensure_repo() {
    if [[ -d "$DOTS_DIR/.git" ]]; then
        log_ok "Using existing repository at $DOTS_DIR"
        return
    fi
    if ! command -v git >/dev/null 2>&1; then
        log_err "git is required to clone $REPO_URL"
        exit 1
    fi
    git clone --depth 1 "$REPO_URL" "$DOTS_DIR"
    log_ok "Cloned repository into $DOTS_DIR"
}

install_dependencies() {
    if ! command -v pacman >/dev/null 2>&1; then
        log_warn "Non-Arch distribution detected; install Rust, GTK4, gtk4-layer-shell, and Hyprland tools manually"
        return
    fi

    local pkgs=(
        rust
        pkgconf
        gtk4
        gtk4-layer-shell
        cairo
        gdk-pixbuf2
        awww
        mpvpaper
        matugen
        cliphist
        wl-clipboard
        grim
        slurp
        satty
        wf-recorder
        hyprpicker
        hypridle
        hyprsunset
        tesseract
        tesseract-data-eng
        cava
        fd
        brightnessctl
        playerctl
        networkmanager
        bluez-utils
        kitty
        fish
        starship
        fastfetch
        btop
        qt5ct
        qt6ct
    )

    local missing=()
    local pkg
    for pkg in "${pkgs[@]}"; do
        if ! pacman -Qi "$pkg" >/dev/null 2>&1; then
            missing+=("$pkg")
        fi
    done

    if [[ "${#missing[@]}" -gt 0 ]]; then
        log_ok "Installing ${#missing[@]} missing packages via pacman"
        sudo pacman -S --needed --noconfirm "${missing[@]}"
    else
        log_ok "All system dependencies already installed"
    fi
}

backup_and_link() {
    local src="$1"
    local dst="$2"
    mkdir -p "$(dirname "$dst")"

    if [[ -L "$dst" ]]; then
        local target
        target="$(readlink -f "$dst" || true)"
        if [[ "$target" == "$(readlink -f "$src")" ]]; then
            return
        fi
        rm -f "$dst"
    elif [[ -e "$dst" ]]; then
        mkdir -p "$BACKUP_DIR"
        mv "$dst" "$BACKUP_DIR/$(basename "$dst")"
        log_warn "Backed up existing $dst to $BACKUP_DIR"
    fi

    ln -s "$src" "$dst"
    log_ok "Linked $dst -> $src"
}

copy_if_missing() {
    local src="$1"
    local dst="$2"
    mkdir -p "$(dirname "$dst")"
    if [[ ! -e "$dst" ]]; then
        cp -a "$src" "$dst"
        log_ok "Seeded $dst"
    fi
}

build_rust_binaries() {
    if ! command -v cargo >/dev/null 2>&1; then
        log_err "cargo not found in PATH"
        exit 1
    fi
    log_ok "Building aether-shell and aether release binaries"
    cargo build --release --manifest-path "$DOTS_DIR/aether/Cargo.toml"
    mkdir -p "$LOCAL_BIN"
    install -m 0755 "$DOTS_DIR/aether/target/release/aether-shell" "$LOCAL_BIN/aether-shell"
    install -m 0755 "$DOTS_DIR/aether/target/release/aether" "$LOCAL_BIN/aether"
    log_ok "Installed binaries into $LOCAL_BIN"
}

link_configs() {
    backup_and_link "$DOTS_DIR/hypr" "$CONFIG_HOME/hypr"
    backup_and_link "$DOTS_DIR/matugen" "$CONFIG_HOME/matugen"
    backup_and_link "$DOTS_DIR/kitty" "$CONFIG_HOME/kitty"
    backup_and_link "$DOTS_DIR/ghostty" "$CONFIG_HOME/ghostty"
    backup_and_link "$DOTS_DIR/fish" "$CONFIG_HOME/fish"
    backup_and_link "$DOTS_DIR/starship/starship.toml" "$CONFIG_HOME/starship.toml"
    backup_and_link "$DOTS_DIR/fastfetch" "$CONFIG_HOME/fastfetch"
    backup_and_link "$DOTS_DIR/btop" "$CONFIG_HOME/btop"
    backup_and_link "$DOTS_DIR/gtk-3.0" "$CONFIG_HOME/gtk-3.0"
    backup_and_link "$DOTS_DIR/gtk-4.0" "$CONFIG_HOME/gtk-4.0"

    # Copy Qt base configs so runtime absolute color_scheme_path edits never dirty git.
    copy_if_missing "$DOTS_DIR/qt5ct/qt5ct.conf" "$CONFIG_HOME/qt5ct/qt5ct.conf"
    copy_if_missing "$DOTS_DIR/qt6ct/qt6ct.conf" "$CONFIG_HOME/qt6ct/qt6ct.conf"
}

main() {
    ensure_repo
    if [[ "${AETHER_SKIP_DEPS:-0}" != "1" ]]; then
        install_dependencies
    fi
    build_rust_binaries
    link_configs
    log_ok "Aether installation complete. Ensure $LOCAL_BIN is in PATH and run: aether start"
}

main "$@"
