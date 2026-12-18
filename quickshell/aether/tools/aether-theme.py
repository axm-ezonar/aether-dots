#!/usr/bin/env python3
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
from pathlib import Path

XDG_CFG = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
AETHER_DIR = XDG_CFG / "quickshell" / "aether"
PALETTE_JSON = AETHER_DIR / "palette.json"
VIDEO_EXTS = {".mp4", ".webm", ".mkv", ".mov", ".m4v"}

PRESETS = {
    "obsidian": {
        "dark": {
            "background": "#0b0c0e", "surface": "#101114", "surface_dim": "#090a0c",
            "surface_lowest": "#08090b", "surface_low": "#14161a",
            "surface_container": "#1a1c21", "surface_high": "#22252b", "surface_highest": "#2c3038",
            "primary": "#e4e7ec", "on_primary": "#0b0c0e",
            "primary_container": "#2a2e36", "on_primary_container": "#f4f6f8",
            "secondary": "#a3aab8", "on_secondary": "#0b0c0e",
            "secondary_container": "#232730", "on_secondary_container": "#dde1e8",
            "tertiary": "#8c99ad", "on_tertiary": "#0b0c0e",
            "error": "#e56b6f", "on_error": "#0b0c0e",
            "on_surface": "#eef0f4", "on_surface_variant": "#9aa1ae",
            "outline": "#59606e", "outline_variant": "#2e333d",
        },
        "light": {
            "background": "#f6f7f9", "surface": "#f6f7f9", "surface_dim": "#ebedf1",
            "surface_lowest": "#ffffff", "surface_low": "#f0f2f5",
            "surface_container": "#e6e8ed", "surface_high": "#dce0e6", "surface_highest": "#cfd4dc",
            "primary": "#16181d", "on_primary": "#ffffff",
            "primary_container": "#dfe3ea", "on_primary_container": "#101216",
            "secondary": "#47505e", "on_secondary": "#ffffff",
            "secondary_container": "#e4e7ee", "on_secondary_container": "#1d2229",
            "tertiary": "#5f6b7c", "on_tertiary": "#ffffff",
            "error": "#c83e46", "on_error": "#ffffff",
            "on_surface": "#121418", "on_surface_variant": "#58606d",
            "outline": "#8c94a3", "outline_variant": "#cfd5df",
        },
    },
    "slate": {
        "dark": {
            "background": "#0f141c", "surface": "#131922", "surface_dim": "#0c1017",
            "surface_lowest": "#0a0e14", "surface_low": "#171f2a",
            "surface_container": "#1d2735", "surface_high": "#253142", "surface_highest": "#303e52",
            "primary": "#8cb8e8", "on_primary": "#0c131d",
            "primary_container": "#223b57", "on_primary_container": "#d9ecff",
            "secondary": "#95adc9", "on_secondary": "#0f1620",
            "secondary_container": "#263447", "on_secondary_container": "#dce6f2",
            "tertiary": "#a5b8d9", "on_tertiary": "#0f1620",
            "error": "#e5737b", "on_error": "#1a0b0d",
            "on_surface": "#e5ecf5", "on_surface_variant": "#96a6ba",
            "outline": "#5a6b82", "outline_variant": "#2f3d50",
        },
        "light": {
            "background": "#f3f6fa", "surface": "#f3f6fa", "surface_dim": "#e4eaf2",
            "surface_lowest": "#ffffff", "surface_low": "#edf1f7",
            "surface_container": "#e1e8f2", "surface_high": "#d5dfec", "surface_highest": "#c6d3e3",
            "primary": "#2f6196", "on_primary": "#ffffff",
            "primary_container": "#d4e6fa", "on_primary_container": "#102a47",
            "secondary": "#4f6885", "on_secondary": "#ffffff",
            "secondary_container": "#dce6f2", "on_secondary_container": "#1d2e42",
            "tertiary": "#596f8f", "on_tertiary": "#ffffff",
            "error": "#c44550", "on_error": "#ffffff",
            "on_surface": "#16202c", "on_surface_variant": "#526378",
            "outline": "#8294ab", "outline_variant": "#c7d3e3",
        },
    },
    "dusk": {
        "dark": {
            "background": "#151219", "surface": "#19161f", "surface_dim": "#110e14",
            "surface_lowest": "#0d0b10", "surface_low": "#1f1b26",
            "surface_container": "#262130", "surface_high": "#302a3c", "surface_highest": "#3c354a",
            "primary": "#c7b2e8", "on_primary": "#171121",
            "primary_container": "#3e3157", "on_primary_container": "#efe6ff",
            "secondary": "#d9b5b0", "on_secondary": "#1f1413",
            "secondary_container": "#473331", "on_secondary_container": "#f7e3e0",
            "tertiary": "#9ec2cf", "on_tertiary": "#101b1f",
            "error": "#e57a8f", "on_error": "#1c0d11",
            "on_surface": "#ede9f5", "on_surface_variant": "#a8a0b8",
            "outline": "#6e6580", "outline_variant": "#3b344a",
        },
        "light": {
            "background": "#f8f6fa", "surface": "#f8f6fa", "surface_dim": "#ece7f2",
            "surface_lowest": "#ffffff", "surface_low": "#f2eef6",
            "surface_container": "#e8e2f0", "surface_high": "#ded6e8", "surface_highest": "#d2c8df",
            "primary": "#684e94", "on_primary": "#ffffff",
            "primary_container": "#e9dff7", "on_primary_container": "#281942",
            "secondary": "#8c5c56", "on_secondary": "#ffffff",
            "secondary_container": "#f5e0dd", "on_secondary_container": "#3d211d",
            "tertiary": "#3d6e7d", "on_tertiary": "#ffffff",
            "error": "#bd405b", "on_error": "#ffffff",
            "on_surface": "#1f1a29", "on_surface_variant": "#615970",
            "outline": "#9086a1", "outline_variant": "#d4cbe0",
        },
    },
    "parchment": {
        "dark": {
            "background": "#141512", "surface": "#181a16", "surface_dim": "#10120f",
            "surface_lowest": "#0c0e0b", "surface_low": "#1f211c",
            "surface_container": "#252822", "surface_high": "#2e322a", "surface_highest": "#393e34",
            "primary": "#a9c7a0", "on_primary": "#131c11",
            "primary_container": "#2e4229", "on_primary_container": "#e1f2dc",
            "secondary": "#c7bfa8", "on_secondary": "#1c1a13",
            "secondary_container": "#3f3b2e", "on_secondary_container": "#f0eadb",
            "tertiary": "#9bb8b3", "on_tertiary": "#101b19",
            "error": "#df7872", "on_error": "#1e0e0d",
            "on_surface": "#eceee8", "on_surface_variant": "#a6ab9e",
            "outline": "#6c7265", "outline_variant": "#393e34",
        },
        "light": {
            "background": "#f6f5f0", "surface": "#f6f5f0", "surface_dim": "#eae8e0",
            "surface_lowest": "#ffffff", "surface_low": "#f0efe8",
            "surface_container": "#e6e4da", "surface_high": "#dcd9cd", "surface_highest": "#d0cdc0",
            "primary": "#456b40", "on_primary": "#ffffff",
            "primary_container": "#d9ebd6", "on_primary_container": "#152b13",
            "secondary": "#6e654e", "on_secondary": "#ffffff",
            "secondary_container": "#ebe5d5", "on_secondary_container": "#2b2619",
            "tertiary": "#3d6b64", "on_tertiary": "#ffffff",
            "error": "#b8453e", "on_error": "#ffffff",
            "on_surface": "#1d1f1a", "on_surface_variant": "#5c6155",
            "outline": "#8d9285", "outline_variant": "#d1cfc4",
        },
    },
    "ember": {
        "dark": {
            "background": "#161211", "surface": "#1b1614", "surface_dim": "#120e0d",
            "surface_lowest": "#0d0a09", "surface_low": "#221c19",
            "surface_container": "#2a221f", "surface_high": "#342a26", "surface_highest": "#413530",
            "primary": "#e2a282", "on_primary": "#21120c",
            "primary_container": "#543222", "on_primary_container": "#fce4d7",
            "secondary": "#d4b499", "on_secondary": "#1f160e",
            "secondary_container": "#473729", "on_secondary_container": "#f5e7db",
            "tertiary": "#b8a89a", "on_tertiary": "#1a1512",
            "error": "#e56b6f", "on_error": "#1f0b0c",
            "on_surface": "#f2ebe8", "on_surface_variant": "#b3a39c",
            "outline": "#75655f", "outline_variant": "#40342f",
        },
        "light": {
            "background": "#faf6f3", "surface": "#faf6f3", "surface_dim": "#efe8e3",
            "surface_lowest": "#ffffff", "surface_low": "#f5efe9",
            "surface_container": "#ebe3dc", "surface_high": "#e2d7ce", "surface_highest": "#d6c8be",
            "primary": "#994e2c", "on_primary": "#ffffff",
            "primary_container": "#f7dfd2", "on_primary_container": "#3d1a0a",
            "secondary": "#7d5b40", "on_secondary": "#ffffff",
            "secondary_container": "#f0e2d5", "on_secondary_container": "#332113",
            "tertiary": "#695d54", "on_tertiary": "#ffffff",
            "error": "#bd3e44", "on_error": "#ffffff",
            "on_surface": "#241c19", "on_surface_variant": "#695a54",
            "outline": "#998880", "outline_variant": "#d9ccc4",
        },
    },
}


def atomic_write(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=str(path.parent), prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(text)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, path)
    except Exception:
        if os.path.exists(tmp):
            os.unlink(tmp)
        raise


def strip_hash(h: str) -> str:
    return h.lstrip("#").lower()


def extract_matugen(image_path: str, mode: str, scheme: str) -> dict:
    expanded = Path(os.path.expanduser(image_path))
    if not expanded.exists():
        raise FileNotFoundError(f"wallpaper not found: {expanded}")

    tmp_frame = None
    target = expanded
    try:
        if expanded.suffix.lower() in VIDEO_EXTS:
            fd, tmp_frame = tempfile.mkstemp(prefix="aether_frame_", suffix=".jpg")
            os.close(fd)
            subprocess.run(
                ["ffmpeg", "-y", "-ss", "00:00:01", "-i", str(expanded),
                 "-vframes", "1", "-q:v", "3", tmp_frame],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True,
            )
            target = Path(tmp_frame)

        proc = subprocess.run(
            ["matugen", "image", str(target), "--source-color-index", "0",
             "-t", scheme, "-m", mode, "-j", "hex"],
            capture_output=True, text=True, check=True,
        )
        raw_colors = json.loads(proc.stdout).get("colors", {})
        mapped = {}
        key_aliases = {
            "surface_container_lowest": "surface_lowest",
            "surface_container_low": "surface_low",
            "surface_container_high": "surface_high",
            "surface_container_highest": "surface_highest",
        }
        for k, v in raw_colors.items():
            if isinstance(v, dict):
                entry = v.get(mode) or v.get("default") or {}
                hex_val = entry.get("color") if isinstance(entry, dict) else entry
                if hex_val:
                    mapped[key_aliases.get(k, k)] = hex_val
        fallback = PRESETS["slate"][mode]
        for k, v in fallback.items():
            mapped.setdefault(k, v)
        return mapped
    finally:
        if tmp_frame and os.path.exists(tmp_frame):
            os.unlink(tmp_frame)


def apply_hyprland(c: dict):
    p = strip_hash(c["primary"])
    t = strip_hash(c["tertiary"])
    o = strip_hash(c["outline_variant"])

    lua = (
        "hl.config({\n"
        "  general = {\n"
        "    col = {\n"
        f'      active_border = {{ colors = {{ "rgba({p}cc)", "rgba({t}99)" }}, angle = 45 }},\n'
        f'      inactive_border = "rgba({o}55)",\n'
        "    },\n"
        "  },\n"
        "})\n"
    )
    conf = (
        "general {\n"
        f"    col.active_border = rgba({p}cc) rgba({t}99) 45deg\n"
        f"    col.inactive_border = rgba({o}55)\n"
        "}\n"
    )
    atomic_write(XDG_CFG / "hypr" / "lua.d" / "colors.lua", lua)
    atomic_write(XDG_CFG / "hypr" / "conf.d" / "colors.conf", conf)

    if (XDG_CFG / "hypr" / "hyprland.lua").exists():
        subprocess.run(["hyprctl", "eval", lua], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        subprocess.run(
            ["hyprctl", "--batch",
             f"keyword general:col.active_border rgba({p}cc) rgba({t}99) 45deg ; keyword general:col.inactive_border rgba({o}55)"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )


def apply_kitty(c: dict):
    text = f"""foreground              {c['on_surface']}
background              {c['surface']}
cursor                  {c['primary']}
cursor_text_color       {c['on_primary']}
selection_foreground    {c['on_primary']}
selection_background    {c['primary']}
active_border_color     {c['primary']}
inactive_border_color   {c['outline_variant']}
url_color               {c['tertiary']}
color0  {c['surface_lowest']}
color8  {c['outline']}
color1  {c['error']}
color9  {c['error']}
color2  {c['primary']}
color10 {c['primary']}
color3  {c['tertiary']}
color11 {c['tertiary']}
color4  {c['secondary']}
color12 {c['secondary']}
color5  {c['tertiary']}
color13 {c['primary']}
color6  {c['secondary']}
color14 {c['tertiary']}
color7  {c['on_surface_variant']}
color15 {c['on_surface']}
"""
    atomic_write(XDG_CFG / "kitty" / "theme.conf", text)
    for pid_dir in Path("/proc").iterdir():
        if not pid_dir.name.isdigit():
            continue
        try:
            if (pid_dir / "comm").read_text().strip() == "kitty":
                os.kill(int(pid_dir.name), signal.SIGUSR1)
        except Exception:
            pass


def apply_fish(c: dict):
    text = f"""set -U fish_color_normal {strip_hash(c['on_surface'])}
set -U fish_color_command {strip_hash(c['primary'])}
set -U fish_color_keyword {strip_hash(c['tertiary'])}
set -U fish_color_param {strip_hash(c['on_surface'])}
set -U fish_color_quote {strip_hash(c['secondary'])}
set -U fish_color_comment {strip_hash(c['outline'])}
set -U fish_color_error {strip_hash(c['error'])}
set -U fish_color_autosuggestion {strip_hash(c['on_surface_variant'])}
set -U fish_color_operator {strip_hash(c['tertiary'])}
"""
    atomic_write(XDG_CFG / "fish" / "theme.fish", text)


def apply_btop(c: dict):
    text = f"""theme[main_bg]="{c['surface']}"
theme[main_fg]="{c['on_surface']}"
theme[title]="{c['on_surface']}"
theme[hi_fg]="{c['primary']}"
theme[selected_bg]="{c['primary_container']}"
theme[selected_fg]="{c['on_primary_container']}"
theme[inactive_fg]="{c['outline']}"
theme[proc_misc]="{c['secondary']}"
theme[cpu_box]="{c['outline_variant']}"
theme[mem_box]="{c['outline_variant']}"
theme[net_box]="{c['outline_variant']}"
theme[proc_box]="{c['outline_variant']}"
theme[div_line]="{c['outline_variant']}"
theme[temp_start]="{c['primary']}"
theme[temp_mid]="{c['tertiary']}"
theme[temp_end]="{c['error']}"
theme[cpu_start]="{c['primary']}"
theme[cpu_mid]="{c['secondary']}"
theme[cpu_end]="{c['error']}"
theme[free_start]="{c['primary']}"
theme[free_end]="{c['secondary']}"
theme[cached_start]="{c['secondary']}"
theme[cached_end]="{c['tertiary']}"
theme[available_start]="{c['primary']}"
theme[available_end]="{c['tertiary']}"
theme[used_start]="{c['tertiary']}"
theme[used_end]="{c['error']}"
theme[download_start]="{c['secondary']}"
theme[download_end]="{c['primary']}"
theme[upload_start]="{c['tertiary']}"
theme[upload_end]="{c['error']}"
"""
    atomic_write(XDG_CFG / "btop" / "themes" / "aether.theme", text)


def apply_gtk(c: dict, mode: str):
    css = f"""@define-color accent_color {c['primary']};
@define-color accent_bg_color {c['primary']};
@define-color accent_fg_color {c['on_primary']};
@define-color window_bg_color {c['surface']};
@define-color window_fg_color {c['on_surface']};
@define-color view_bg_color {c['surface_low']};
@define-color view_fg_color {c['on_surface']};
@define-color headerbar_bg_color {c['surface_container']};
@define-color headerbar_fg_color {c['on_surface']};
@define-color card_bg_color {c['surface_container']};
@define-color card_fg_color {c['on_surface']};
@define-color popover_bg_color {c['surface_high']};
@define-color popover_fg_color {c['on_surface']};
@define-color sidebar_bg_color {c['surface_low']};
@define-color sidebar_fg_color {c['on_surface']};
@define-color destructive_color {c['error']};
@define-color destructive_bg_color {c['error']};
@define-color destructive_fg_color {c['on_error']};
"""
    for ver in ("gtk-3.0", "gtk-4.0"):
        atomic_write(XDG_CFG / ver / "aether.css", css)
    scheme = "prefer-dark" if mode == "dark" else "prefer-light"
    subprocess.run(["gsettings", "set", "org.gnome.desktop.interface", "color-scheme", scheme],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def apply_qt(c: dict):
    active = ", ".join([
        c["on_surface"], c["surface_container"], c["surface_highest"],
        c["surface_high"], c["surface_dim"], c["outline_variant"],
        c["on_surface"], c["on_primary"], c["on_surface"], c["surface_low"],
        c["surface"], "#000000", c["primary"], c["on_primary"],
        c["tertiary"], c["secondary"], c["surface_container"], c["surface"],
        c["surface_high"], c["on_surface"], c["on_surface_variant"],
    ])
    disabled = ", ".join([
        c["on_surface_variant"], c["surface_low"], c["surface_high"],
        c["surface_container"], c["surface_dim"], c["outline_variant"],
        c["on_surface_variant"], c["on_surface_variant"], c["on_surface_variant"],
        c["surface_low"], c["surface"], "#000000",
        c["outline_variant"], c["on_surface_variant"], c["outline"], c["outline"],
        c["surface_container"], c["surface"], c["surface_container"],
        c["on_surface_variant"], c["outline"],
    ])
    body = f"[ColorScheme]\nactive_colors={active}\ndisabled_colors={disabled}\ninactive_colors={active}\n"
    for ver in ("qt5ct", "qt6ct"):
        scheme_path = XDG_CFG / ver / "colors" / "aether.conf"
        atomic_write(scheme_path, body)
        conf = XDG_CFG / ver / f"{ver}.conf"
        if conf.exists():
            txt = conf.read_text(encoding="utf-8")
            line = f"color_scheme_path={scheme_path}"
            if "color_scheme_path=" in txt:
                txt = re.sub(r"color_scheme_path=.*", line, txt)
            else:
                txt = txt.replace("[Appearance]", f"[Appearance]\n{line}", 1)
            atomic_write(conf, txt)


def main():
    cfg_file = AETHER_DIR / "config.json"
    cfg = json.loads(cfg_file.read_text(encoding="utf-8")) if cfg_file.exists() else {}
    theme_cfg = cfg.get("theme", {})
    wp_cfg = cfg.get("wallpaper", {})

    arg = sys.argv[1] if len(sys.argv) > 1 else "apply"
    mode = theme_cfg.get("mode", "dark")
    preset = theme_cfg.get("preset", "adaptive")
    scheme = theme_cfg.get("matugen_scheme", "scheme-expressive")
    wallpaper = wp_cfg.get("current", "")
    cfg_tool = str(AETHER_DIR / "tools" / "aether-config.py")

    if arg in ("dark", "light"):
        mode = arg
        subprocess.run([sys.executable, cfg_tool, "set", "theme.mode", json.dumps(mode)], check=False)
    elif arg in PRESETS:
        preset = arg
        subprocess.run([sys.executable, cfg_tool, "set", "theme.preset", json.dumps(preset)], check=False)
    elif arg in ("adaptive", "wallpaper"):
        preset = "adaptive"
        if len(sys.argv) > 2:
            wallpaper = sys.argv[2]
            subprocess.run([sys.executable, cfg_tool, "set", "wallpaper.current", json.dumps(wallpaper)], check=False)
        subprocess.run([sys.executable, cfg_tool, "set", "theme.preset", json.dumps("adaptive")], check=False)
    elif arg == "scheme" and len(sys.argv) > 2:
        scheme = sys.argv[2]
        subprocess.run([sys.executable, cfg_tool, "set", "theme.matugen_scheme", json.dumps(scheme)], check=False)

    if preset in PRESETS:
        colors = dict(PRESETS[preset][mode])
    else:
        try:
            colors = extract_matugen(wallpaper, mode, scheme)
        except Exception:
            colors = dict(PRESETS["slate"][mode])

    payload = {
        "mode": mode,
        "preset": preset,
        "scheme": scheme,
        "wallpaper": wallpaper,
        "colors": colors,
    }
    atomic_write(PALETTE_JSON, json.dumps(payload, indent=2) + "\n")
    apply_hyprland(colors)
    apply_kitty(colors)
    apply_fish(colors)
    apply_btop(colors)
    apply_gtk(colors, mode)
    apply_qt(colors)
    print(json.dumps({"ok": True, "mode": mode, "preset": preset, "primary": colors["primary"]}))


if __name__ == "__main__":
    main()
