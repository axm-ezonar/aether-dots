# Aether

Pure-Rust Wayland desktop shell and modular CachyOS / Arch Hyprland dotfiles built with GTK4, `gtk4-layer-shell`, `gtk4-session-lock`, Cairo optics, Tokio IPC, and `zbus` DBus.

## Screenshots

| Desktop, Top Bar & Floating Dock | Unified In-Place Dashboard |
| --- | --- |
| ![Desktop Top Bar and Dock](screenshots/01-desktop-bar-dock.png) | ![Unified Dashboard](screenshots/02-unified-dashboard.png) |

| Unified Control Center | Dynamic Island Deck |
| --- | --- |
| ![Control Center](screenshots/03-control-center.png) | ![Dynamic Island](screenshots/04-dynamic-island.png) |

| Color Palette Studio (Live OKLCH Sync) | Cursor Studio |
| --- | --- |
| ![Color Palette Studio](screenshots/07-color-palette-studio.png) | ![Cursor Studio](screenshots/08-cursor-studio.png) |

## Architecture

Aether is organized as a 4-crate Cargo workspace (`aether/`) alongside modular system dotfiles:

- `aether-core`: Atomic TOML config with hot-reload and versioned snapshots, perceptual OKLCH dominant-hue wallpaper extractor, 26 curated color palettes, `matugen` and direct app theme sync, async Hyprland UNIX socket IPC (supports both Hyprland 0.57+ `hyprland.lua` and `hyprland.conf`), `zbus` DBus Notifications daemon, MPRIS + synced lyrics (`lrclib.net`), PipeWire audio engine, ThinkPad `BAT0` charge threshold control, Wallhaven search, cursor/icon/font scanners, and UNIX IPC protocol.
- `aether-ui`: Liquid Glass Cairo optical renderer (refractive lens rim, `1px` specular edge, pointer sheen, wallpaper luminance tinting, concentric radii), demand-driven 60Hz VSync critically damped springs, custom vector icons (rounded-capsule battery in 4 styles, Wi-Fi, volume, bell, app glyphs), sparklines, and 4-mode audio spectrum visualizer.
- `aether-shell`: Single unified top `wlr-layer-shell` surface with locked `exclusive_zone` and dynamic Cairo Wayland input-region masking so Dashboard, Control Center, Calendar, Notification Center, Audio Mixer, Clipboard, Process Monitor, and Dynamic Island expand in-place with zero separate WM windows; plus Floating Dock, Spotlight Command Palette (`=`, `>`, `@`, `/`, `!`, `:`), Workspace Overview, Keybind Cheat Sheet, OSD/Toasts, Eyedropper swatch pill, Wallpaper-layer Widgets, `gtk4-session-lock` lockscreen, and the 26-page Settings Studio.
- `aether-cli`: Fast `aether` IPC CLI binary (`~/.local/bin/aether`).

## Install (Arch / CachyOS)

Run directly from GitHub:

```bash
curl -fsSL https://raw.githubusercontent.com/axm-ezonar/aether-dots/main/install.sh | bash
```

Or clone and install manually:

```bash
git clone https://github.com/axm-ezonar/aether-dots.git ~/aether-dots
cd ~/aether-dots
./install.sh
```

Ensure `~/.local/bin` is on your `PATH`, reload Hyprland (`hyprctl reload`), and start the shell:

```bash
aether start
```

## Keybinds

| Shortcut | Action |
| --- | --- |
| `SUPER + SPACE` | Spotlight Command Palette (`=calc`, `>shell`, `@window`, `/file`, `!clip`, `:symbol`) |
| `SUPER + TAB` | Visual Workspace Overview |
| `SUPER + D` | Unified Dashboard drop-down |
| `SUPER + C` | Unified Control Center drop-down |
| `SUPER + V` | Clipboard history (`cliphist`) |
| `SUPER + W` | Adaptive Wallpaper Studio |
| `SUPER + N` | Notification Center drawer |
| `SUPER + P` | Process Monitor drop-down |
| `SUPER + ,` | 26-page Aether Settings Studio |
| `SUPER + /` | Searchable Keybind Cheat Sheet |
| `SUPER + S` | Toggle Scratchpad drawer |
| `SUPER + SHIFT + O` | Region Screen OCR (`grim` + `slurp` + `tesseract`) |
| `SUPER + SHIFT + C` | Eyedropper Color Picker (`hyprpicker`, HEX/RGB/HSL/OKLCH) |
| `SUPER + SHIFT + Scroll` | Adaptive cursor zoom in / out |
| `SUPER + SHIFT + Z` | Reset display zoom to `1.00x` |
| `SUPER + ALT + G` | Toggle Game Mode (strips blur, shadows, gaps, animations, visualizers) |
| `SUPER + ALT + M` | Toggle Deep Focus Mode |
| `SUPER + L` | Lock session (`gtk4-session-lock`) |
| `Print` / `SHIFT + Print` | Region screenshot / annotate in `satty` |
| `SUPER + SHIFT + R` | Toggle `wf-recorder` screen recording |

## CLI Reference

```text
aether start | stop | reload | status
aether ipc <dashboard|control-center|launcher|overview|clipboard|notifications|procmon|keybinds|island> toggle
aether ipc settings [page-id]
aether ipc wallpaper open | <path> | sync
aether ipc theme <light|dark|wallpaper|preset-id>
aether ipc theme style <liquid-glass|frosted-crystal|minimal-pills|edge-to-edge|editorial-matte|oled-contrast|compact-pro|translucent-clean>
aether ipc shader <normal|vibrance|warm|blue-light|grayscale|high-contrast|crt|colorblind>
aether ipc gamemode toggle | focus toggle | lock
aether zoom <in|out|reset>
aether volume <raise|lower|mute|mic-mute>
aether brightness <raise|lower>
aether ocr | colorpicker | scratchpad [name] | rollback [snapshot]
```

## Dependencies

Core runtime packages installed by `install.sh` on Arch / CachyOS:

| Category | Packages |
| --- | --- |
| Build & UI | `rust`, `pkgconf`, `gtk4`, `gtk4-layer-shell`, `cairo`, `gdk-pixbuf2` |
| Wayland Utilities | `awww`, `mpvpaper`, `matugen`, `cliphist`, `wl-clipboard`, `hypridle`, `hyprsunset`, `hyprpicker` |
| Capture & Tools | `grim`, `slurp`, `satty`, `wf-recorder`, `tesseract`, `tesseract-data-eng`, `fd`, `cava` |
| System & CLI | `brightnessctl`, `playerctl`, `networkmanager`, `bluez-utils`, `kitty`, `fish`, `starship`, `fastfetch`, `btop`, `qt5ct`, `qt6ct` |

## Hardware Notes

Tuned for Intel UHD 620 @ 1920x1080 60Hz (ThinkPad T14s):
- Compositor blur defaults to `size = 5`, `passes = 2`, `new_optimizations = true`, `xray = false`.
- Frame clock callbacks stop automatically once springs settle; PipeWire spectrum stops when hidden or when a fullscreen app is active.
- Video wallpapers auto-pause on battery and fullscreen.
- ThinkPad charge thresholds (`/sys/class/power_supply/BAT0/charge_control_end_threshold`) are exposed directly in Settings Studio page 26.

## License

MIT — see [LICENSE](LICENSE).
