#!/usr/bin/env python3
"""Cache the two explicitly approved archives; never extract or execute them.

Run inside the existing rootless development container, as documented in README.
"""
import hashlib
import json
from pathlib import Path
import urllib.request

root = Path(__file__).resolve().parents[2]
records = json.loads((root / "packaging/flatpak/pdf-sources.json").read_text())
destination = root / ".cache/flatpak/downloads"
destination.mkdir(parents=True, exist_ok=True)
for record in records:
    if record["name"] not in {"poppler-26.11.0.tar.xz", "poppler-data-0.4.12.tar.gz"}:
        raise SystemExit("Unapproved source name; review download scope")
    if record["url"] != "https://poppler.freedesktop.org/" + record["name"]:
        raise SystemExit("Unapproved source URL; review download scope")
    target = destination / record["name"]
    if target.is_symlink():
        raise SystemExit("Refusing symlink in source cache")
    if target.exists():
        data = target.read_bytes()
    else:
        with urllib.request.urlopen(record["url"], timeout=60) as response:
            data = response.read(record["size"] + 1)
    if len(data) != record["size"] or hashlib.sha256(data).hexdigest() != record["sha256"]:
        raise SystemExit(f"Source size/hash mismatch: {target}; preserve for investigation")
    if not target.exists():
        with target.open("xb") as output:
            output.write(data)
    print("Verified:", record["name"], record["sha256"])
