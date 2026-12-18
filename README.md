# aether-dots

Modular Hyprland desktop shell (Quickshell / Qt6 / QML) and CachyOS/Arch Linux dotfiles repository.
Built and tuned for 1080p @ 60Hz Intel UHD 620 hardware with touchscreen support, event-driven IPC/DBus/PipeWire backends, and automatic shader/animation culling.

## Screenshots

| Dashboard | Control Center |
| :---: | :---: |
| ![Dashboard](screenshots/dashboard.png) | ![Control Center](screenshots/control-center.png) |

| Settings Studio | Wallpaper Studio |
| :---: | :---: |
| ![Settings Studio](screenshots/settings.png) | ![Wallpaper Studio](screenshots/wallpapers.png) |

| Spotlight Launcher | Dynamic Island |
| :---: | :---: |
| ![Spotlight Launcher](screenshots/launcher.png) | ![Dynamic Island](screenshots/island.png) |

## Repository Structure

```text
aether-dots/
├── install.sh                  Idempotent backup, asset build, and symlink installer
├── bin/aether                  CLI and IPC controller (~/.local/bin/aether)
├── quickshell/aether/
│   ├── shell.qml               ShellRoot entrypoint with lazy-loaded overlays
│   ├── config.toml             Single-source hot-reloaded configuration
│   ├── theme/                  8pt spacing grid, concentric radii, 4-step elevation, motion curves
│   ├── services/               Typed Quickshell singletons (Hyprland, PipeWire, MPRIS, UPower, PAM)
│   ├── components/             Atomic QML primitives (Surface, Icon, ToggleRow, SliderRow, TabRail)
│   ├── modules/                Bar, Dynamic Island, Dock, Dashboard, Control Center, Launcher,
│   │                           Clipboard, Process Monitor, Keybinds, Region Capture, Lockscreen,
│   │                           Wallpaper Studio, and per-page Settings Studio
│   ├── shaders/                Qt6 GLSL wallpaper transition shader (radial, wave, dissolve, fade)
│   └── tools/                  Native C PipeWire visualizer (aether-vis.c) and Python backends
├── hypr/                       Modular Hyprland suite (conf.d/*.conf + lua.d/*.lua),
│                               hypridle.conf, hyprsunset.conf, and 5 GLSL screen shaders
├── matugen/                    Material 3 palette templates for shell, WM, terminal, GTK, Qt, btop
├── kitty/                      Auto-themed Kitty terminal configuration
├── fish/                       Interactive Fish configuration and dynamic palette hook
├── starship/                   Minimal prompt configuration
├── fastfetch/                  System fetch layout
├── btop/                       Themed btop configuration
├── gtk-3.0/ & gtk-4.0/         Synced GTK palette, font, and cursor settings
└── qt5ct/ & qt6ct/             Synced Qt palette and font configuration
```

## Architecture Notes

- **Design Tokens:** 8pt spacing scale (`4, 8, 12, 16, 20, 24, 32`), concentric corner radius derivation (`max(4, outer - padding)`), 4-level tonal elevation (`surfaceBase`, `surfaceRaised`, `surfaceOverlay`, `surfaceInteractive`), `Inter` UI typography, `JetBrainsMono Nerd Font` with OpenType tabular numerals (`tnum`) on telemetry/clocks, and `Material Symbols Rounded` vector icons.
- **Performance & Culling:** Heavy overlays mount on demand via `LazyLoader`. The GLSL wallpaper transition shader only renders during active transitions. The 24-band C PipeWire spectrum analyzer (`aether-vis`) is spawned only while the expanded island or dashboard is open and audio is playing. Video wallpapers pause automatically on battery, fullscreen, Game Mode, or Focus Mode.
- **Dynamic Theming:** `aether-theme.py` extracts Material 3 palettes via `matugen` (`Adaptive`) or applies built-in curated palettes (`Obsidian`, `Slate`, `Dusk`, `Parchment`, `Ember`) across light and dark modes, updating the shell, Hyprland borders, Kitty, Fish, btop, GTK3/4, and Qt5ct/Qt6ct atomically.
- **Cursor Sync:** `aether-cursor.py` switches installed cursor themes and sizes live across `hyprctl setcursor`, `gsettings`, `gtk-3.0/settings.ini`, `gtk-4.0/settings.ini`, and Hyprland startup env vars.

## Dependencies (CachyOS / Arch)

```bash
sudo pacman -S --needed \
  hyprland quickshell qt6-declarative qt6-multimedia qt6-shadertools qt6-svg qt6-tools \
  matugen pipewire wireplumber wl-clipboard grim satty wf-recorder wlsunset \
  brightnessctl playerctl networkmanager bluez-utils power-profiles-daemon \
  kitty fish fastfetch btop qt5ct qt6ct jq python gcc
```

Fonts used by default: `Inter` (static weights), `JetBrainsMono Nerd Font`, and `Material Symbols Rounded`.

## Installation

```bash
git clone https://github.com/axm-ezonar/aether-dots.git ~/aether-dots
cd ~/aether-dots
./install.sh
```

`install.sh` backs up any non-symlinked directories under `~/.config/` to `~/.config-backups/pre-aether-<timestamp>/`, compiles `aether-vis` and `wallpaper_transition.frag.qsb`, creates symlinks, syncs the initial palette and cursor, and reloads Hyprland + Aether.

## Keybinds

| Binding | Action |
| :--- | :--- |
| `SUPER + SPACE` | Spotlight launcher (apps, `=math`, `>shell`, `g`/`gh`/`aw`/`yt`/`ddg` search, wallpapers) |
| `SUPER + D` / top-edge swipe | Dashboard (media, spectrum, sparklines, Open-Meteo weather, calendar) |
| `SUPER + C` / right-edge swipe | Control center (Wi-Fi, Bluetooth, PipeWire mixer/EQ/balance/mono, night light, shaders) |
| `SUPER + V` | Clipboard history (text and image thumbnails, pin, delete) |
| `SUPER + W` | Wallpaper studio (grid and gallery views, favorites, transitions, palettes) |
| `SUPER + ,` | Settings studio (appearance, bar, cursor, display/idle, lockscreen, plugins, snapshots) |
| `SUPER + /` | Searchable keybind reference |
| `SUPER + P` | Live process monitor |
| `SUPER + N` | Notification history drawer |
| `SUPER + ALT + G` | Game mode (disables blur, rounding, shadows, animations, gaps; restores on toggle) |
| `SUPER + ALT + M` | Focus mode (minimal zero-gap profile; restores on toggle) |
| `SUPER + SHIFT + Scroll` / `Z` | Display zoom in, out, and reset |
| `Print` / `SHIFT + Print` | Region screenshot / region screenshot with Satty annotation |
| `SUPER + Print` | Full-screen screenshot |
| `SUPER + SHIFT + R` | Toggle `wf-recorder` screen recording |
| `SUPER + L` | Session lock (`WlSessionLock` with PAM and `fprintd`) |
| `SUPER + R` | Reload shell |

## CLI Reference

```bash
aether start | stop | reload | status
aether rollback [snapshot]
aether ipc <launcher|dashboard|control-center|clipboard|wallpaper|keybinds|settings|procmon|notifications> [toggle|open]
aether ipc <gamemode|focus> [toggle|on|off]
aether ipc theme <adaptive|obsidian|slate|dusk|parchment|ember|dark|light>
aether ipc shader <none|vibrance|warm|crt|grayscale|colorblind>
aether ipc cursor <theme> [size]
aether ipc screenshot <region|window|full> [--edit]
aether ipc record toggle
aether ipc lock
aether zoom <in|out|reset>
```

## License

MIT — see [LICENSE](LICENSE).
