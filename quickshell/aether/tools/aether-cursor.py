#!/usr/bin/env python3
import configparser
import json
import os
import subprocess
import sys
from pathlib import Path

XDG_CFG = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
XDG_DATA = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local" / "share")))
AETHER_DIR = XDG_CFG / "quickshell" / "aether"


def list_themes() -> list[str]:
    found = set()
    for base in (Path("/usr/share/icons"), XDG_DATA / "icons", Path.home() / ".icons"):
        if not base.exists():
            continue
        for entry in base.iterdir():
            if entry.is_dir() and (entry / "cursors").is_dir():
                found.add(entry.name)
    return sorted(found)


def update_gtk_ini(path: Path, theme: str, size: int):
    path.parent.mkdir(parents=True, exist_ok=True)
    cp = configparser.ConfigParser()
    if path.exists():
        cp.read(path, encoding="utf-8")
    if "Settings" not in cp:
        cp["Settings"] = {}
    cp["Settings"]["gtk-cursor-theme-name"] = theme
    cp["Settings"]["gtk-cursor-theme-size"] = str(size)
    with open(path, "w", encoding="utf-8") as f:
        cp.write(f, space_around_delimiters=False)


def update_hypr_autostart(theme: str, size: int):
    lua_path = XDG_CFG / "hypr" / "lua.d" / "autostart.lua"
    if lua_path.exists():
        lines = lua_path.read_text(encoding="utf-8").splitlines()
        out = []
        for line in lines:
            if 'hl.env("XCURSOR_THEME"' in line:
                out.append(f'hl.env("XCURSOR_THEME", "{theme}")')
            elif 'hl.env("XCURSOR_SIZE"' in line:
                out.append(f'hl.env("XCURSOR_SIZE", "{size}")')
            else:
                out.append(line)
        lua_path.write_text("\n".join(out) + "\n", encoding="utf-8")

    conf_path = XDG_CFG / "hypr" / "conf.d" / "autostart.conf"
    if conf_path.exists():
        lines = conf_path.read_text(encoding="utf-8").splitlines()
        out = []
        for line in lines:
            if line.startswith("env = XCURSOR_THEME,"):
                out.append(f"env = XCURSOR_THEME,{theme}")
            elif line.startswith("env = XCURSOR_SIZE,"):
                out.append(f"env = XCURSOR_SIZE,{size}")
            else:
                out.append(line)
        conf_path.write_text("\n".join(out) + "\n", encoding="utf-8")


def apply_cursor(theme: str, size: int):
    size = max(16, min(48, int(size)))
    subprocess.run(["hyprctl", "setcursor", theme, str(size)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run(["gsettings", "set", "org.gnome.desktop.interface", "cursor-theme", theme],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run(["gsettings", "set", "org.gnome.desktop.interface", "cursor-size", str(size)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    update_gtk_ini(XDG_CFG / "gtk-3.0" / "settings.ini", theme, size)
    update_gtk_ini(XDG_CFG / "gtk-4.0" / "settings.ini", theme, size)
    update_hypr_autostart(theme, size)

    cfg_script = str(AETHER_DIR / "tools" / "aether-config.py")
    subprocess.run([sys.executable, cfg_script, "set", "cursor.theme", json.dumps(theme)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run([sys.executable, cfg_script, "set", "cursor.size", str(size)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(json.dumps({"ok": True, "theme": theme, "size": size}))


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "list"
    if cmd == "list":
        print(json.dumps(list_themes()))
    elif cmd == "set":
        theme = sys.argv[2]
        size = int(sys.argv[3]) if len(sys.argv) > 3 else 24
        apply_cursor(theme, size)
    elif cmd == "apply":
        cfg_file = AETHER_DIR / "config.json"
        theme, size = "Bibata-Modern-Classic", 24
        if cfg_file.exists():
            data = json.loads(cfg_file.read_text(encoding="utf-8"))
            theme = data.get("cursor", {}).get("theme", theme)
            size = int(data.get("cursor", {}).get("size", size))
        apply_cursor(theme, size)
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
