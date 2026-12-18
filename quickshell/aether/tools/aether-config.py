#!/usr/bin/env python3
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime
from pathlib import Path

XDG_CFG = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
AETHER_DIR = XDG_CFG / "quickshell" / "aether"
TOML_PATH = AETHER_DIR / "config.toml"
JSON_PATH = AETHER_DIR / "config.json"
SNAPSHOT_DIR = AETHER_DIR / "presets" / "snapshots"


def _fmt_toml(val) -> str:
    if isinstance(val, bool):
        return "true" if val else "false"
    if isinstance(val, int):
        return str(val)
    if isinstance(val, float):
        s = f"{val:.4g}"
        return s if "." in s else f"{s}.0"
    if isinstance(val, str):
        return '"' + val.replace("\\", "\\\\").replace('"', '\\"') + '"'
    if isinstance(val, list):
        return "[" + ", ".join(_fmt_toml(x) for x in val) + "]"
    raise TypeError(f"Unsupported type: {type(val)}")


def dump_toml(data: dict) -> str:
    lines: list[str] = []

    def emit(prefix: str, table: dict):
        scalars = {k: v for k, v in table.items() if not isinstance(v, dict)}
        nested = {k: v for k, v in table.items() if isinstance(v, dict)}
        if prefix:
            lines.append(f"[{prefix}]")
        for k, v in scalars.items():
            lines.append(f"{k} = {_fmt_toml(v)}")
        if prefix or scalars:
            lines.append("")
        for k, v in nested.items():
            emit(f"{prefix}.{k}" if prefix else k, v)

    emit("", data)
    return "\n".join(lines).rstrip() + "\n"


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


def load_config() -> dict:
    with open(TOML_PATH, "rb") as f:
        return tomllib.load(f)


def sync_json(data: dict | None = None) -> dict:
    if data is None:
        data = load_config()
    atomic_write(JSON_PATH, json.dumps(data, indent=2) + "\n")
    return data


def save_config(data: dict):
    atomic_write(TOML_PATH, dump_toml(data))
    sync_json(data)


def sync_hypr_rounding(rounding: int):
    r = max(0, min(24, int(rounding)))
    if (XDG_CFG / "hypr" / "hyprland.lua").exists():
        subprocess.run(["hyprctl", "eval", f"hl.config({{ decoration = {{ rounding = {r} }} }})"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        subprocess.run(["hyprctl", "keyword", "decoration:rounding", str(r)],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def set_dotted(data: dict, dotted: str, raw_val: str):
    parts = dotted.split(".")
    cur = data
    for p in parts[:-1]:
        if p not in cur or not isinstance(cur[p], dict):
            cur[p] = {}
        cur = cur[p]
    try:
        val = json.loads(raw_val)
    except Exception:
        val = raw_val
    cur[parts[-1]] = val


def get_dotted(data: dict, dotted: str):
    cur = data
    for p in dotted.split("."):
        if isinstance(cur, dict) and p in cur:
            cur = cur[p]
        else:
            return None
    return cur


def create_snapshot(label: str = "manual") -> str:
    SNAPSHOT_DIR.mkdir(parents=True, exist_ok=True)
    clean = "".join(c if c.isalnum() or c in "-_" else "_" for c in label)[:32] or "snapshot"
    ts = datetime.now().strftime("%Y%m%d-%H%M%S")
    dest = SNAPSHOT_DIR / f"{ts}_{clean}.toml"
    shutil.copy2(TOML_PATH, dest)
    for old in sorted(SNAPSHOT_DIR.glob("*.toml"))[:-25]:
        old.unlink(missing_ok=True)
    return dest.name


def list_snapshots() -> list[dict]:
    SNAPSHOT_DIR.mkdir(parents=True, exist_ok=True)
    out = []
    for p in sorted(SNAPSHOT_DIR.glob("*.toml"), reverse=True):
        st = p.stat()
        out.append({"name": p.name, "path": str(p), "mtime": int(st.st_mtime), "size": st.st_size})
    return out


def restore_snapshot(name: str = "latest") -> str:
    snaps = list_snapshots()
    if not snaps:
        raise FileNotFoundError("no snapshots available")
    target = Path(snaps[0]["path"]) if name in ("", "latest") else (SNAPSHOT_DIR / name)
    if not target.exists():
        for s in snaps:
            if name in s["name"]:
                target = Path(s["path"])
                break
    if not target.exists():
        raise FileNotFoundError(f"snapshot not found: {name}")
    shutil.copy2(target, TOML_PATH)
    data = sync_json()
    sync_hypr_rounding(data.get("general", {}).get("rounding", 12))
    return target.name


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "sync"
    if cmd == "sync":
        sync_json()
        print("ok")
    elif cmd == "get":
        print(json.dumps(get_dotted(load_config(), sys.argv[2])))
    elif cmd == "set":
        data = load_config()
        set_dotted(data, sys.argv[2], sys.argv[3])
        save_config(data)
        if sys.argv[2] == "general.rounding":
            sync_hypr_rounding(get_dotted(data, "general.rounding"))
        print("ok")
    elif cmd == "snapshot":
        print(create_snapshot(sys.argv[2] if len(sys.argv) > 2 else "manual"))
    elif cmd == "snapshots":
        print(json.dumps(list_snapshots()))
    elif cmd == "rollback":
        print(restore_snapshot(sys.argv[2] if len(sys.argv) > 2 else "latest"))
    elif cmd == "export":
        dest = Path(os.path.expanduser(sys.argv[2]))
        shutil.copy2(TOML_PATH, dest)
        print(str(dest))
    elif cmd == "import":
        src = Path(os.path.expanduser(sys.argv[2]))
        with open(src, "rb") as f:
            data = tomllib.load(f)
        create_snapshot("pre-import")
        save_config(data)
        print("ok")
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
