#!/usr/bin/env python3
import datetime
import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

XDG_CFG = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
XDG_CACHE = Path(os.environ.get("XDG_CACHE_HOME", str(Path.home() / ".cache")))
AETHER_DIR = XDG_CFG / "quickshell" / "aether"
CACHE_DIR = XDG_CACHE / "aether"
RUN_DIR = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "aether"
THUMB_DIR = CACHE_DIR / "thumbs"
MAX_THUMB_BYTES = 80 * 1024 * 1024

IMAGE_EXTS = {".jpg", ".jpeg", ".png", ".webp", ".avif", ".bmp"}
VIDEO_EXTS = {".mp4", ".webm", ".mkv", ".mov", ".m4v"}
SHADER_NAMES = ("none", "vibrance", "warm", "crt", "grayscale", "colorblind")

# Processes that must never appear in user process termination lists.
PROTECTED_TOKENS = (
    "antigravity",
    "/opt/antigravity",
    ".gemini/antigravity",
    "language_server",
    "sidecar_sdk",
    "hyprland",
    "quickshell",
    "systemd",
    "dbus-broker",
    "dbus-daemon",
    "pipewire",
    "wireplumber",
    "xdg-desktop-portal",
    "polkit",
    "sddm",
    "gdm",
    "greetd",
)

WMO_CODES = {
    0: ("Clear", "sunny"), 1: ("Mostly Clear", "partly_cloudy_day"), 2: ("Partly Cloudy", "partly_cloudy_day"),
    3: ("Overcast", "cloud"), 45: ("Fog", "foggy"), 48: ("Rime Fog", "foggy"),
    51: ("Light Drizzle", "rainy_light"), 53: ("Drizzle", "rainy"), 55: ("Heavy Drizzle", "rainy"),
    61: ("Light Rain", "rainy"), 63: ("Rain", "rainy"), 65: ("Heavy Rain", "rainy_heavy"),
    71: ("Light Snow", "weather_snowy"), 73: ("Snow", "weather_snowy"), 75: ("Heavy Snow", "weather_snowy"),
    80: ("Showers", "rainy"), 81: ("Rain Showers", "rainy"), 82: ("Heavy Showers", "rainy_heavy"),
    95: ("Thunderstorm", "thunderstorm"), 96: ("Storm & Hail", "thunderstorm"), 99: ("Severe Storm", "thunderstorm"),
}


def hypr_is_lua() -> bool:
    return (XDG_CFG / "hypr" / "hyprland.lua").exists()


def hypr_apply(lua_code: str, conf_batch: str):
    if hypr_is_lua():
        subprocess.run(["hyprctl", "eval", lua_code], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        subprocess.run(["hyprctl", "--batch", conf_batch], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def hypr_get(opt: str):
    try:
        d = json.loads(subprocess.check_output(["hyprctl", "getoption", opt, "-j"], text=True, timeout=2))
        for k in ("bool", "int", "float", "custom", "str"):
            if k in d:
                return d[k]
    except Exception:
        pass
    return None


def is_protected(comm: str, cmdline: str, exe: str) -> bool:
    blob = f"{comm} {cmdline} {exe}".lower()
    return any(tok in blob for tok in PROTECTED_TOKENS)


def list_processes(sort_by: str = "cpu", query: str = ""):
    out = subprocess.check_output(["ps", "-eo", "pid,pcpu,pmem,rss,comm,args", "--no-headers"], text=True, timeout=3)
    items = []
    q = query.strip().lower()
    for line in out.splitlines():
        parts = line.strip().split(None, 5)
        if len(parts) < 5:
            continue
        pid = int(parts[0])
        if pid <= 2:
            continue
        comm = parts[4]
        args = parts[5] if len(parts) > 5 else comm
        exe = ""
        try:
            exe = os.readlink(f"/proc/{pid}/exe")
        except Exception:
            pass
        if is_protected(comm, args, exe):
            continue
        if q and q not in comm.lower() and q not in args.lower():
            continue
        items.append({
            "pid": pid, "name": comm, "cmd": args[:140],
            "cpu": float(parts[1]), "mem": float(parts[2]),
            "rssMb": round(int(parts[3]) / 1024.0, 1),
        })
    items.sort(key=(lambda x: x["rssMb"]) if sort_by == "mem" else (lambda x: x["cpu"]), reverse=True)
    print(json.dumps(items[:45]))


def safe_kill(pid: int):
    if pid <= 2:
        print(json.dumps({"ok": False, "error": "protected"}))
        return
    try:
        comm = Path(f"/proc/{pid}/comm").read_text(encoding="utf-8").strip()
        cmdline = Path(f"/proc/{pid}/cmdline").read_bytes().replace(b"\x00", b" ").decode("utf-8", errors="ignore")
        exe = ""
        try:
            exe = os.readlink(f"/proc/{pid}/exe")
        except Exception:
            pass
        if is_protected(comm, cmdline, exe):
            print(json.dumps({"ok": False, "error": "protected"}))
            return
        os.kill(pid, signal.SIGTERM)
        print(json.dumps({"ok": True, "pid": pid, "name": comm}))
    except Exception as e:
        print(json.dumps({"ok": False, "error": str(e)}))


def wifi_list():
    try:
        enabled = subprocess.check_output(["nmcli", "radio", "wifi"], text=True, timeout=2).strip() == "enabled"
        nets = []
        if enabled:
            out = subprocess.check_output(["nmcli", "-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "dev", "wifi", "list"], text=True, timeout=6)
            seen = set()
            for line in out.splitlines():
                p = line.split(":")
                if len(p) < 4 or not p[1] or p[1] in seen:
                    continue
                seen.add(p[1])
                nets.append({
                    "ssid": p[1], "active": p[0] == "*",
                    "signal": int(p[2]) if p[2].isdigit() else 0,
                    "security": ":".join(p[3:]) or "Open",
                })
            nets.sort(key=lambda x: (not x["active"], -x["signal"]))
        print(json.dumps({"enabled": enabled, "networks": nets[:20]}))
    except Exception as e:
        print(json.dumps({"enabled": False, "networks": [], "error": str(e)}))


def bt_list():
    try:
        powered = "Powered: yes" in subprocess.check_output(["bluetoothctl", "show"], text=True, timeout=3)
        devs = []
        if powered:
            for line in subprocess.check_output(["bluetoothctl", "devices"], text=True, timeout=3).splitlines():
                if not line.startswith("Device "):
                    continue
                parts = line.split(" ", 2)
                if len(parts) < 3:
                    continue
                info = subprocess.check_output(["bluetoothctl", "info", parts[1]], text=True, timeout=2)
                devs.append({
                    "mac": parts[1], "name": parts[2],
                    "connected": "Connected: yes" in info, "paired": "Paired: yes" in info,
                })
            devs.sort(key=lambda d: (not d["connected"], not d["paired"], d["name"].lower()))
        print(json.dumps({"powered": powered, "devices": devs[:20]}))
    except Exception as e:
        print(json.dumps({"powered": False, "devices": [], "error": str(e)}))


def apply_shader(name: str):
    name = name.lower() if name.lower() in SHADER_NAMES else "none"
    shader_path = "" if name == "none" else str(XDG_CFG / "hypr" / "shaders" / f"{name}.glsl")
    if shader_path and not Path(shader_path).exists():
        shader_path = ""
        name = "none"

    hypr_apply(
        f'hl.config({{ decoration = {{ screen_shader = "{shader_path}" }} }})',
        f'keyword decoration:screen_shader "{shader_path}"',
    )
    (XDG_CFG / "hypr" / "lua.d" / "shaders.lua").write_text(
        f'hl.config({{\n  decoration = {{\n    screen_shader = "{shader_path}",\n  }},\n}})\n',
        encoding="utf-8",
    )
    (XDG_CFG / "hypr" / "conf.d" / "shaders.conf").write_text(
        f"decoration {{\n    screen_shader = {shader_path}\n}}\n",
        encoding="utf-8",
    )
    subprocess.run([sys.executable, str(AETHER_DIR / "tools" / "aether-config.py"),
                    "set", "display.screen_shader", json.dumps(name)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(json.dumps({"ok": True, "shader": name}))


def apply_gamma(val: str):
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    for pf, comm in ((RUN_DIR / "wlsunset.pid", "wlsunset"), (RUN_DIR / "hyprsunset.pid", "hyprsunset")):
        if pf.exists():
            try:
                pid = int(pf.read_text(encoding="utf-8").strip())
                if Path(f"/proc/{pid}/comm").read_text(encoding="utf-8").strip() == comm:
                    os.kill(pid, signal.SIGTERM)
            except Exception:
                pass
            pf.unlink(missing_ok=True)

    if val in ("off", "6500", "reset"):
        apply_shader("none")
        print(json.dumps({"enabled": False, "temperature": 6500}))
        return

    try:
        temp = max(2500, min(6500, int(val)))
    except ValueError:
        temp = 4000
    if temp >= 6450:
        print(json.dumps({"enabled": False, "temperature": 6500}))
        return

    if shutil.which("hyprsunset"):
        p = subprocess.Popen(["hyprsunset", "-t", str(temp)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        (RUN_DIR / "hyprsunset.pid").write_text(str(p.pid), encoding="utf-8")
    elif shutil.which("wlsunset"):
        low = max(2000, temp - 1)
        p = subprocess.Popen(["wlsunset", "-t", str(low), "-T", str(temp), "-S", "00:00", "-s", "00:01"],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        (RUN_DIR / "wlsunset.pid").write_text(str(p.pid), encoding="utf-8")
    else:
        apply_shader("warm")
    print(json.dumps({"enabled": True, "temperature": temp}))


def write_idle_config(dim_s: int, lock_s: int, dpms_s: int):
    dim_s = max(30, min(3600, int(dim_s)))
    lock_s = max(dim_s + 30, min(7200, int(lock_s)))
    dpms_s = max(lock_s + 30, min(10800, int(dpms_s)))
    body = f"""general {{
    lock_cmd = aether ipc lock
    before_sleep_cmd = aether ipc lock
    after_sleep_cmd = hyprctl dispatch dpms on
    ignore_dbus_inhibit = false
}}

listener {{
    timeout = {dim_s}
    on-timeout = brightnessctl -s set 20%
    on-resume = brightnessctl -r
}}

listener {{
    timeout = {lock_s}
    on-timeout = aether ipc lock
}}

listener {{
    timeout = {dpms_s}
    on-timeout = hyprctl dispatch dpms off
    on-resume = hyprctl dispatch dpms on
}}
"""
    (XDG_CFG / "hypr" / "hypridle.conf").write_text(body, encoding="utf-8")
    cfg_tool = str(AETHER_DIR / "tools" / "aether-config.py")
    subprocess.run([sys.executable, cfg_tool, "set", "display.idle_dim_sec", str(dim_s)], stdout=subprocess.DEVNULL)
    subprocess.run([sys.executable, cfg_tool, "set", "display.idle_lock_sec", str(lock_s)], stdout=subprocess.DEVNULL)
    subprocess.run([sys.executable, cfg_tool, "set", "display.idle_dpms_sec", str(dpms_s)], stdout=subprocess.DEVNULL)
    print(json.dumps({"ok": True, "dim": dim_s, "lock": lock_s, "dpms": dpms_s}))


def list_wallpapers(directory: str):
    base = Path(os.path.expanduser(directory))
    THUMB_DIR.mkdir(parents=True, exist_ok=True)
    items = []
    if base.exists():
        for p in sorted(base.iterdir()):
            if not p.is_file():
                continue
            ext = p.suffix.lower()
            if ext in IMAGE_EXTS:
                items.append({"name": p.stem, "filename": p.name, "path": str(p), "thumb": str(p), "isVideo": False})
            elif ext in VIDEO_EXTS:
                h = hashlib.md5(str(p).encode()).hexdigest()[:12]
                thumb = THUMB_DIR / f"vid_{h}.jpg"
                if not thumb.exists() and shutil.which("ffmpeg"):
                    subprocess.run(["ffmpeg", "-y", "-ss", "00:00:01", "-i", str(p), "-vframes", "1", "-vf", "scale=480:-1", "-q:v", "5", str(thumb)],
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                items.append({"name": p.stem, "filename": p.name, "path": str(p), "thumb": str(thumb) if thumb.exists() else "", "isVideo": True})

    files = sorted(THUMB_DIR.glob("*"), key=lambda p: p.stat().st_mtime)
    total = sum(p.stat().st_size for p in files if p.is_file())
    while total > MAX_THUMB_BYTES and files:
        v = files.pop(0)
        sz = v.stat().st_size
        try:
            v.unlink()
            total -= sz
        except OSError:
            break
    print(json.dumps(items))


def fetch_weather(lat: float = 0.0, lon: float = 0.0, city: str = "Auto"):
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    loc_cache = CACHE_DIR / "location.json"
    weather_cache = CACHE_DIR / "weather.json"

    if (lat == 0.0 and lon == 0.0) or city == "Auto":
        if loc_cache.exists() and (time.time() - loc_cache.stat().st_mtime) < 86400:
            loc = json.loads(loc_cache.read_text(encoding="utf-8"))
            lat, lon, city = loc["lat"], loc["lon"], loc["city"]
        else:
            for url in ("http://ip-api.com/json/?fields=city,lat,lon", "https://ipinfo.io/json"):
                try:
                    with urllib.request.urlopen(url, timeout=4) as r:
                        d = json.loads(r.read().decode())
                    if "lat" in d and "lon" in d:
                        lat, lon, city = float(d["lat"]), float(d["lon"]), d.get("city", "Local")
                    elif "loc" in d:
                        a, b = d["loc"].split(",")
                        lat, lon, city = float(a), float(b), d.get("city", "Local")
                    loc_cache.write_text(json.dumps({"lat": lat, "lon": lon, "city": city}), encoding="utf-8")
                    break
                except Exception:
                    continue
            if lat == 0.0 and lon == 0.0:
                lat, lon, city = 52.52, 13.41, "Local"

    url = (
        f"https://api.open-meteo.com/v1/forecast?latitude={lat:.4f}&longitude={lon:.4f}"
        "&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code"
        "&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=5"
    )
    for _ in range(2):
        try:
            with urllib.request.urlopen(url, timeout=5) as r:
                data = json.loads(r.read().decode())
            cur = data.get("current", {})
            desc, icon = WMO_CODES.get(int(cur.get("weather_code", 0)), ("Clear", "sunny"))
            daily = data.get("daily", {})
            days = []
            for i, dt_str in enumerate(daily.get("time", [])[:5]):
                _, dicon = WMO_CODES.get(int(daily.get("weather_code", [0] * 5)[i]), ("Clear", "sunny"))
                days.append({
                    "day": datetime.date.fromisoformat(dt_str).strftime("%a"),
                    "icon": dicon,
                    "max": round(daily.get("temperature_2m_max", [0] * 5)[i]),
                    "min": round(daily.get("temperature_2m_min", [0] * 5)[i]),
                })
            result = {
                "ok": True, "city": city,
                "temp": round(cur.get("temperature_2m", 0)),
                "feelsLike": round(cur.get("apparent_temperature", 0)),
                "humidity": int(cur.get("relative_humidity_2m", 0)),
                "wind": round(cur.get("wind_speed_10m", 0)),
                "description": desc, "icon": icon, "forecast": days,
            }
            weather_cache.write_text(json.dumps(result), encoding="utf-8")
            print(json.dumps(result))
            return
        except Exception:
            time.sleep(0.5)

    if weather_cache.exists():
        print(weather_cache.read_text(encoding="utf-8"))
    else:
        print(json.dumps({"ok": False, "city": city, "temp": 0, "description": "Offline", "icon": "cloud_off", "forecast": []}))


def toggle_gamemode(action: str = "toggle"):
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    sf = RUN_DIR / "gamemode-state.json"
    on = sf.exists()
    want = (not on) if action == "toggle" else (action == "on")
    cfg_tool = str(AETHER_DIR / "tools" / "aether-config.py")

    if want and not on:
        try:
            prev_pp = subprocess.check_output(["powerprofilesctl", "get"], text=True, timeout=2).strip()
        except Exception:
            prev_pp = "balanced"
        sf.write_text(json.dumps({
            "blur": bool(hypr_get("decoration:blur:enabled")),
            "shadow": bool(hypr_get("decoration:shadow:enabled")),
            "rounding": int(hypr_get("decoration:rounding") or 12),
            "animations": bool(hypr_get("animations:enabled")),
            "power_profile": prev_pp,
        }), encoding="utf-8")
        hypr_apply(
            "hl.config({ animations = { enabled = false }, decoration = { rounding = 0, shadow = { enabled = false }, blur = { enabled = false } }, general = { gaps_in = 0, gaps_out = 0, border_size = 1 } })",
            "keyword animations:enabled 0 ; keyword decoration:shadow:enabled 0 ; keyword decoration:blur:enabled 0 ; keyword general:gaps_in 0 ; keyword general:gaps_out 0 ; keyword decoration:rounding 0",
        )
        subprocess.run(["powerprofilesctl", "set", "performance"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "modes.game_mode", "true"], stdout=subprocess.DEVNULL)
        print(json.dumps({"game_mode": True}))
    elif not want and on:
        saved = json.loads(sf.read_text(encoding="utf-8"))
        sf.unlink(missing_ok=True)
        r = int(saved.get("rounding", 12))
        b_a = "true" if saved.get("animations", True) else "false"
        b_s = "true" if saved.get("shadow", True) else "false"
        b_b = "true" if saved.get("blur", True) else "false"
        hypr_apply(
            f"hl.config({{ animations = {{ enabled = {b_a} }}, decoration = {{ rounding = {r}, shadow = {{ enabled = {b_s} }}, blur = {{ enabled = {b_b} }} }}, general = {{ gaps_in = 4, gaps_out = 8, border_size = 1 }} }})",
            f"keyword animations:enabled {1 if saved.get('animations', True) else 0} ; keyword decoration:shadow:enabled {1 if saved.get('shadow', True) else 0} ; keyword decoration:blur:enabled {1 if saved.get('blur', True) else 0} ; keyword general:gaps_in 4 ; keyword general:gaps_out 8 ; keyword decoration:rounding {r}",
        )
        subprocess.run(["powerprofilesctl", "set", saved.get("power_profile", "balanced")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "modes.game_mode", "false"], stdout=subprocess.DEVNULL)
        print(json.dumps({"game_mode": False}))
    else:
        print(json.dumps({"game_mode": on}))


def toggle_focus(action: str = "toggle"):
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    sf = RUN_DIR / "focus-state.json"
    on = sf.exists()
    want = (not on) if action == "toggle" else (action == "on")
    cfg_tool = str(AETHER_DIR / "tools" / "aether-config.py")
    theme_tool = str(AETHER_DIR / "tools" / "aether-theme.py")

    if want and not on:
        cfg = json.loads((AETHER_DIR / "config.json").read_text(encoding="utf-8")) if (AETHER_DIR / "config.json").exists() else {}
        sf.write_text(json.dumps({
            "profile": cfg.get("general", {}).get("profile", "glass"),
            "preset": cfg.get("theme", {}).get("preset", "adaptive"),
            "bar_autohide": cfg.get("bar", {}).get("autohide", False),
            "rounding": cfg.get("general", {}).get("rounding", 12),
        }), encoding="utf-8")
        hypr_apply(
            "hl.config({ decoration = { rounding = 0, blur = { enabled = false } }, general = { gaps_in = 0, gaps_out = 0, border_size = 1 } })",
            "keyword decoration:blur:enabled 0 ; keyword general:gaps_in 0 ; keyword general:gaps_out 0 ; keyword decoration:rounding 0",
        )
        subprocess.run([sys.executable, cfg_tool, "set", "general.profile", '"minimal"'], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "bar.autohide", "true"], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "modes.focus_mode", "true"], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, theme_tool, "obsidian"], stdout=subprocess.DEVNULL)
        print(json.dumps({"focus_mode": True}))
    elif not want and on:
        saved = json.loads(sf.read_text(encoding="utf-8"))
        sf.unlink(missing_ok=True)
        r = int(saved.get("rounding", 12))
        hypr_apply(
            f"hl.config({{ decoration = {{ rounding = {r}, blur = {{ enabled = true }} }}, general = {{ gaps_in = 4, gaps_out = 8, border_size = 1 }} }})",
            f"keyword decoration:blur:enabled 1 ; keyword general:gaps_in 4 ; keyword general:gaps_out 8 ; keyword decoration:rounding {r}",
        )
        subprocess.run([sys.executable, cfg_tool, "set", "general.profile", json.dumps(saved.get("profile", "glass"))], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "bar.autohide", json.dumps(saved.get("bar_autohide", False))], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, cfg_tool, "set", "modes.focus_mode", "false"], stdout=subprocess.DEVNULL)
        subprocess.run([sys.executable, theme_tool, saved.get("preset", "adaptive")], stdout=subprocess.DEVNULL)
        print(json.dumps({"focus_mode": False}))
    else:
        print(json.dumps({"focus_mode": on}))


def screentime(tick: bool = False):
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    sf = CACHE_DIR / "screentime.json"
    today = datetime.date.today().isoformat()
    data = {"date": today, "minutes": 0}
    if sf.exists():
        try:
            loaded = json.loads(sf.read_text(encoding="utf-8"))
            if loaded.get("date") == today:
                data = loaded
        except Exception:
            pass
    if tick:
        data["minutes"] = int(data.get("minutes", 0)) + 1
        sf.write_text(json.dumps(data), encoding="utf-8")
    print(json.dumps(data))


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "processes":
        list_processes(sys.argv[2] if len(sys.argv) > 2 else "cpu", sys.argv[3] if len(sys.argv) > 3 else "")
    elif cmd == "kill":
        safe_kill(int(sys.argv[2]))
    elif cmd == "wifi-list":
        wifi_list()
    elif cmd == "wifi-toggle":
        cur = subprocess.check_output(["nmcli", "radio", "wifi"], text=True).strip()
        nxt = "off" if cur == "enabled" else "on"
        subprocess.run(["nmcli", "radio", "wifi", nxt], check=False)
        print(json.dumps({"enabled": nxt == "on"}))
    elif cmd == "wifi-connect":
        args = ["nmcli", "dev", "wifi", "connect", sys.argv[2]]
        if len(sys.argv) > 3 and sys.argv[3]:
            args += ["password", sys.argv[3]]
        res = subprocess.run(args, capture_output=True, text=True, timeout=15)
        print(json.dumps({"ok": res.returncode == 0, "msg": (res.stdout or res.stderr).strip()}))
    elif cmd == "bt-list":
        bt_list()
    elif cmd == "bt-toggle":
        nxt = "off" if "Powered: yes" in subprocess.check_output(["bluetoothctl", "show"], text=True) else "on"
        subprocess.run(["bluetoothctl", "power", nxt], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        print(json.dumps({"powered": nxt == "on"}))
    elif cmd == "bt-connect":
        subprocess.run(["bluetoothctl", "connect", sys.argv[2]], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif cmd == "bt-disconnect":
        subprocess.run(["bluetoothctl", "disconnect", sys.argv[2]], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif cmd == "bt-scan":
        subprocess.Popen(["bluetoothctl", "--timeout", "8", "scan", "on"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        print(json.dumps({"scanning": True}))
    elif cmd == "gamma":
        apply_gamma(sys.argv[2] if len(sys.argv) > 2 else "off")
    elif cmd == "shader":
        apply_shader(sys.argv[2] if len(sys.argv) > 2 else "none")
    elif cmd == "idle":
        write_idle_config(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]))
    elif cmd == "wallpapers":
        list_wallpapers(sys.argv[2] if len(sys.argv) > 2 else "~/Pictures/Wallpapers")
    elif cmd == "weather":
        fetch_weather(float(sys.argv[2]) if len(sys.argv) > 2 else 0.0,
                      float(sys.argv[3]) if len(sys.argv) > 3 else 0.0,
                      sys.argv[4] if len(sys.argv) > 4 else "Auto")
    elif cmd == "gamemode":
        toggle_gamemode(sys.argv[2] if len(sys.argv) > 2 else "toggle")
    elif cmd == "focus":
        toggle_focus(sys.argv[2] if len(sys.argv) > 2 else "toggle")
    elif cmd == "screentime":
        screentime("--tick" in sys.argv)
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
