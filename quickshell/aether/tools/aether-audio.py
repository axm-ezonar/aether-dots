#!/usr/bin/env python3
import json
import os
import signal
import subprocess
import sys
from pathlib import Path

RUN_DIR = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "aether"
STATE_FILE = RUN_DIR / "audio-state.json"
EQ_PID_FILE = RUN_DIR / "eq-filter.pid"
MONO_MOD_FILE = RUN_DIR / "mono-module.id"

EQ_PRESETS = {
    "flat": [0.0, 0.0, 0.0, 0.0, 0.0],
    "bass": [5.0, 2.5, 0.0, -0.5, 1.0],
    "vocal": [-2.0, 0.5, 3.8, 2.8, -1.0],
    "studio": [1.5, 0.0, -0.5, 1.5, 2.0],
    "night": [-3.0, 1.5, 2.5, 1.0, -3.5],
}


def load_state() -> dict:
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    if STATE_FILE.exists():
        try:
            return json.loads(STATE_FILE.read_text(encoding="utf-8"))
        except Exception:
            pass
    return {"eq": "flat", "balance": 0.0, "mono": False}


def save_state(st: dict):
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    STATE_FILE.write_text(json.dumps(st), encoding="utf-8")


def pactl_json(args: list[str]):
    try:
        return json.loads(subprocess.check_output(["pactl", "-f", "json"] + args, text=True, timeout=3))
    except Exception:
        return []


def default_dev(kind: str) -> str:
    try:
        return subprocess.check_output(["pactl", f"get-default-{kind}"], text=True, timeout=2).strip()
    except Exception:
        return ""


def parse_vol(vol_obj: dict) -> tuple[int, int]:
    if not isinstance(vol_obj, dict):
        return (50, 50)
    vals = []
    for ch in vol_obj.values():
        vp = str(ch.get("value_percent", "50%")).rstrip("%")
        vals.append(int(vp) if vp.isdigit() else 50)
    if not vals:
        return (50, 50)
    return (vals[0], vals[0]) if len(vals) == 1 else (vals[0], vals[1])


def status():
    st = load_state()
    def_sink = default_dev("sink")
    def_src = default_dev("source")

    sinks = []
    for s in pactl_json(["list", "sinks"]):
        name = s.get("name", "")
        if "aether_eq" in name or "aether_mono" in name:
            continue
        vl, vr = parse_vol(s.get("volume", {}))
        sinks.append({
            "id": s.get("index"), "name": name,
            "description": s.get("description") or name,
            "volume": round((vl + vr) / 2), "muted": bool(s.get("mute", False)),
            "isDefault": name == def_sink,
        })

    sources = []
    for s in pactl_json(["list", "sources"]):
        name = s.get("name", "")
        if ".monitor" in name:
            continue
        vl, vr = parse_vol(s.get("volume", {}))
        sources.append({
            "id": s.get("index"), "name": name,
            "description": s.get("description") or name,
            "volume": round((vl + vr) / 2), "muted": bool(s.get("mute", False)),
            "isDefault": name == def_src,
        })

    apps = []
    for si in pactl_json(["list", "sink-inputs"]):
        props = si.get("properties", {})
        app_name = props.get("application.name") or props.get("media.name") or "Audio Stream"
        if app_name.lower() == "aether-vis":
            continue
        vl, vr = parse_vol(si.get("volume", {}))
        apps.append({
            "id": si.get("index"), "name": app_name,
            "media": props.get("media.name") or "",
            "volume": round((vl + vr) / 2), "muted": bool(si.get("mute", False)),
        })

    print(json.dumps({
        "sinks": sinks, "sources": sources, "apps": apps,
        "eq": st.get("eq", "flat"), "balance": st.get("balance", 0.0), "mono": bool(st.get("mono", False)),
    }))


def set_balance(bal: float):
    bal = max(-1.0, min(1.0, bal))
    st = load_state()
    st["balance"] = round(bal, 2)
    save_state(st)
    def_sink = default_dev("sink")
    base = 70
    for s in pactl_json(["list", "sinks"]):
        if s.get("name") == def_sink:
            vl, vr = parse_vol(s.get("volume", {}))
            base = max(vl, vr, 5)
            break
    left = int(round(base * (1.0 if bal <= 0 else (1.0 - bal))))
    right = int(round(base * (1.0 if bal >= 0 else (1.0 + bal))))
    subprocess.run(["pactl", "set-sink-volume", "@DEFAULT_SINK@", f"{left}%", f"{right}%"],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(json.dumps({"balance": st["balance"]}))


def set_mono(enabled: bool):
    st = load_state()
    if MONO_MOD_FILE.exists():
        mod_id = MONO_MOD_FILE.read_text(encoding="utf-8").strip()
        if mod_id.isdigit():
            subprocess.run(["pactl", "unload-module", mod_id], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        MONO_MOD_FILE.unlink(missing_ok=True)
    if enabled:
        master = default_dev("sink")
        try:
            mod_id = subprocess.check_output(
                ["pactl", "load-module", "module-remap-sink", f"master={master}",
                 "sink_name=aether_mono", "channels=2", "channel_map=mono,mono",
                 "sink_properties=device.description=Aether-Mono"],
                text=True, timeout=3,
            ).strip()
            MONO_MOD_FILE.write_text(mod_id, encoding="utf-8")
            subprocess.run(["pactl", "set-default-sink", "aether_mono"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        except Exception:
            enabled = False
    st["mono"] = enabled
    save_state(st)
    print(json.dumps({"mono": enabled}))


def stop_eq():
    if EQ_PID_FILE.exists():
        try:
            pid = int(EQ_PID_FILE.read_text(encoding="utf-8").strip())
            if Path(f"/proc/{pid}/comm").read_text(encoding="utf-8").strip() == "pipewire":
                os.kill(pid, signal.SIGTERM)
        except Exception:
            pass
        EQ_PID_FILE.unlink(missing_ok=True)


def set_eq(preset: str):
    preset = preset.lower() if preset.lower() in EQ_PRESETS else "flat"
    st = load_state()
    stop_eq()
    if preset != "flat":
        gains = EQ_PRESETS[preset]
        freqs = [60.0, 230.0, 910.0, 3600.0, 12000.0]
        nodes, links = [], []
        for idx, (freq, gain) in enumerate(zip(freqs, gains), start=1):
            btype = "bq_lowshelf" if idx == 1 else ("bq_highshelf" if idx == 5 else "bq_peaking")
            nodes.append(f'{{ type = builtin name = eq_{idx} label = {btype} control = {{ "Freq" = {freq} "Q" = 1.0 "Gain" = {gain} }} }}')
            if idx > 1:
                links.append(f'{{ output = "eq_{idx - 1}:Out" input = "eq_{idx}:In" }}')
        eq_conf = RUN_DIR / "aether-eq.conf"
        eq_conf.write_text(f"""context.modules = [
  {{ name = libpipewire-module-filter-chain
    args = {{
      node.description = "Aether EQ ({preset})"
      media.name = "Aether EQ"
      filter.graph = {{
        nodes = [ {" ".join(nodes)} ]
        links = [ {" ".join(links)} ]
      }}
      audio.channels = 2
      audio.position = [ FL FR ]
      capture.props = {{ node.name = "aether_eq_sink" media.class = Audio/Sink priority.session = 1500 }}
      playback.props = {{ node.name = "aether_eq_out" node.passive = true }}
    }}
  }}
]
""", encoding="utf-8")
        p = subprocess.Popen(["pipewire", "-c", str(eq_conf)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        EQ_PID_FILE.write_text(str(p.pid), encoding="utf-8")
    st["eq"] = preset
    save_state(st)
    print(json.dumps({"eq": preset}))


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "status"
    if cmd == "status":
        status()
    elif cmd == "set-sink":
        subprocess.run(["pactl", "set-default-sink", sys.argv[2]], check=False)
    elif cmd == "set-source":
        subprocess.run(["pactl", "set-default-source", sys.argv[2]], check=False)
    elif cmd == "app-vol":
        subprocess.run(["pactl", "set-sink-input-volume", sys.argv[2], f"{int(sys.argv[3])}%"], check=False)
    elif cmd == "app-mute":
        subprocess.run(["pactl", "set-sink-input-mute", sys.argv[2], "toggle"], check=False)
    elif cmd == "balance":
        set_balance(float(sys.argv[2]))
    elif cmd == "mono":
        set_mono(sys.argv[2].lower() in ("1", "true", "on"))
    elif cmd == "eq":
        set_eq(sys.argv[2])
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
