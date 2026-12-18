#!/usr/bin/env python3
import json
import subprocess

MOD_MAP = [(64, "SUPER"), (4, "CTRL"), (8, "ALT"), (1, "SHIFT")]


def decode_mods(mask: int) -> list[str]:
    return [name for bit, name in MOD_MAP if mask & bit]


def classify(dispatcher: str, desc: str, key: str) -> tuple[str, str]:
    dl = desc.lower()
    if desc:
        if any(k in dl for k in ("game mode", "focus mode")):
            return "Modes", desc
        if any(k in dl for k in ("screenshot", "record")):
            return "Capture", desc
        if "zoom" in dl:
            return "Display", desc
        if any(k in dl for k in ("volume", "brightness", "audio", "mic", "media", "track", "pause", "play")):
            return "Media", desc
        if "workspace" in dl:
            return "Workspaces", desc
        if any(k in dl for k in ("focus ", "window", "resize", "move ", "floating", "maximized")):
            return "Windows", desc
        if "lock" in dl:
            return "System", desc
        return "Shell", desc
    if "focus" in dispatcher:
        return "Windows", f"Focus ({key})"
    return "System", dispatcher.replace("HL.Dispatcher(", "").rstrip(")")


def main():
    try:
        binds = json.loads(subprocess.check_output(["hyprctl", "binds", "-j"], text=True, timeout=3))
    except Exception:
        binds = []

    seen = set()
    items = []
    for b in binds:
        key = b.get("key") or ""
        if not key:
            continue
        mods = decode_mods(int(b.get("modmask", 0)))
        combo = " + ".join(mods + [key])
        disp = b.get("dispatcher", "")
        desc = b.get("description", "")
        sig = (combo, desc)
        if sig in seen:
            continue
        seen.add(sig)
        cat, label = classify(disp, desc, key)
        items.append({"combo": combo, "category": cat, "description": label})

    order = {"Shell": 0, "Modes": 1, "Capture": 2, "Display": 3, "Media": 4, "Windows": 5, "Workspaces": 6, "System": 7}
    items.sort(key=lambda x: (order.get(x["category"], 9), x["combo"]))
    print(json.dumps(items))


if __name__ == "__main__":
    main()
