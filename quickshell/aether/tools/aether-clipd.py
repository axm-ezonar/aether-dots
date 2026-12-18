#!/usr/bin/env python3
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
import time
from pathlib import Path

XDG_CACHE = Path(os.environ.get("XDG_CACHE_HOME", str(Path.home() / ".cache")))
CACHE_DIR = XDG_CACHE / "aether" / "clipboard"
IMG_DIR = CACHE_DIR / "images"
DB_PATH = CACHE_DIR / "history.db"
MAX_ENTRIES = 200
MAX_IMG_BYTES = 50 * 1024 * 1024


def init_db() -> sqlite3.Connection:
    IMG_DIR.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(str(DB_PATH))
    conn.execute("""
        CREATE TABLE IF NOT EXISTS entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hash TEXT UNIQUE,
            kind TEXT NOT NULL,
            mime TEXT NOT NULL,
            preview TEXT NOT NULL,
            content TEXT,
            image_path TEXT,
            pinned INTEGER DEFAULT 0,
            created_at REAL NOT NULL
        )
    """)
    conn.commit()
    return conn


def prune(conn: sqlite3.Connection):
    rows = conn.execute(
        "SELECT id, image_path FROM entries WHERE pinned = 0 ORDER BY created_at DESC LIMIT -1 OFFSET ?",
        (MAX_ENTRIES,),
    ).fetchall()
    for rid, img in rows:
        if img and os.path.exists(img):
            try:
                os.unlink(img)
            except OSError:
                pass
        conn.execute("DELETE FROM entries WHERE id = ?", (rid,))

    imgs = sorted(IMG_DIR.glob("*"), key=lambda p: p.stat().st_mtime)
    total = sum(p.stat().st_size for p in imgs if p.is_file())
    while total > MAX_IMG_BYTES and imgs:
        victim = imgs.pop(0)
        sz = victim.stat().st_size
        conn.execute("DELETE FROM entries WHERE image_path = ? AND pinned = 0", (str(victim),))
        try:
            victim.unlink()
            total -= sz
        except OSError:
            break
    conn.commit()


def ingest():
    try:
        mimes = [m.strip() for m in subprocess.check_output(["wl-paste", "--list-types"], text=True, timeout=2).splitlines() if m.strip()]
    except Exception:
        return
    if not mimes:
        return

    conn = init_db()
    now = time.time()

    img_mime = next((m for m in mimes if m in ("image/png", "image/jpeg", "image/webp")), None)
    if img_mime:
        try:
            data = subprocess.check_output(["wl-paste", "--type", img_mime], timeout=3)
        except Exception:
            return
        if not data or len(data) > 15 * 1024 * 1024:
            return
        digest = hashlib.sha256(data).hexdigest()
        ext = img_mime.split("/")[-1].replace("jpeg", "jpg")
        img_path = IMG_DIR / f"{digest[:16]}.{ext}"
        if not img_path.exists():
            img_path.write_bytes(data)
        conn.execute(
            """INSERT INTO entries (hash, kind, mime, preview, content, image_path, created_at)
               VALUES (?, 'image', ?, ?, NULL, ?, ?)
               ON CONFLICT(hash) DO UPDATE SET created_at = excluded.created_at""",
            (digest, img_mime, f"Image ({len(data) // 1024} KB)", str(img_path), now),
        )
        conn.commit()
        prune(conn)
        return

    if any(m.startswith("text/plain") for m in mimes) or "UTF8_STRING" in mimes:
        try:
            text = subprocess.check_output(["wl-paste", "--no-newline"], text=True, timeout=2)
        except Exception:
            return
        if not text or not text.strip() or len(text) > 512 * 1024:
            return
        digest = hashlib.sha256(text.encode("utf-8", errors="ignore")).hexdigest()
        preview = " ".join(text.strip().splitlines())[:160]
        conn.execute(
            """INSERT INTO entries (hash, kind, mime, preview, content, image_path, created_at)
               VALUES (?, 'text', 'text/plain', ?, ?, NULL, ?)
               ON CONFLICT(hash) DO UPDATE SET created_at = excluded.created_at""",
            (digest, preview, text, now),
        )
        conn.commit()
        prune(conn)


def list_entries(query: str = ""):
    conn = init_db()
    if query:
        q = f"%{query.lower()}%"
        rows = conn.execute(
            """SELECT id, kind, mime, preview, image_path, pinned, created_at
               FROM entries WHERE lower(preview) LIKE ? OR lower(coalesce(content,'')) LIKE ?
               ORDER BY pinned DESC, created_at DESC LIMIT 80""",
            (q, q),
        ).fetchall()
    else:
        rows = conn.execute(
            """SELECT id, kind, mime, preview, image_path, pinned, created_at
               FROM entries ORDER BY pinned DESC, created_at DESC LIMIT 80"""
        ).fetchall()
    print(json.dumps([
        {
            "id": r[0], "kind": r[1], "mime": r[2], "preview": r[3],
            "imagePath": r[4] or "", "pinned": bool(r[5]), "createdAt": int(r[6]),
        }
        for r in rows
    ]))


def copy_entry(entry_id: int):
    conn = init_db()
    row = conn.execute("SELECT kind, mime, content, image_path FROM entries WHERE id = ?", (entry_id,)).fetchone()
    if not row:
        return
    kind, mime, content, img_path = row
    if kind == "image" and img_path and os.path.exists(img_path):
        with open(img_path, "rb") as f:
            subprocess.Popen(["wl-copy", "--type", mime], stdin=f, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif content is not None:
        p = subprocess.Popen(["wl-copy"], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        p.communicate(content.encode("utf-8"))
    conn.execute("UPDATE entries SET created_at = ? WHERE id = ?", (time.time(), entry_id))
    conn.commit()


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "list"
    if cmd == "ingest":
        ingest()
    elif cmd == "watch":
        os.execvp("wl-paste", ["wl-paste", "--watch", sys.executable, str(Path(__file__).resolve()), "ingest"])
    elif cmd == "list":
        list_entries(sys.argv[2] if len(sys.argv) > 2 else "")
    elif cmd == "copy":
        copy_entry(int(sys.argv[2]))
    elif cmd == "pin":
        conn = init_db()
        conn.execute("UPDATE entries SET pinned = CASE WHEN pinned = 1 THEN 0 ELSE 1 END WHERE id = ?", (int(sys.argv[2]),))
        conn.commit()
    elif cmd == "delete":
        conn = init_db()
        row = conn.execute("SELECT image_path FROM entries WHERE id = ?", (int(sys.argv[2]),)).fetchone()
        if row and row[0] and os.path.exists(row[0]):
            try:
                os.unlink(row[0])
            except OSError:
                pass
        conn.execute("DELETE FROM entries WHERE id = ?", (int(sys.argv[2]),))
        conn.commit()
    elif cmd == "clear":
        conn = init_db()
        include_pinned = "--all" in sys.argv
        sql = "SELECT image_path FROM entries" if include_pinned else "SELECT image_path FROM entries WHERE pinned = 0"
        for (img,) in conn.execute(sql).fetchall():
            if img and os.path.exists(img):
                try:
                    os.unlink(img)
                except OSError:
                    pass
        conn.execute("DELETE FROM entries" if include_pinned else "DELETE FROM entries WHERE pinned = 0")
        conn.commit()
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
