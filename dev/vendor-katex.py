#!/usr/bin/env python3
"""Download the pinned KaTeX distribution after manual installation approval.

No npm install, package hooks, or downloaded scripts are executed. Only a
strict set of regular distribution files is copied from the verified archive.
"""

import base64
import hashlib
import io
import json
from pathlib import Path
import re
import tarfile
import urllib.request

VERSION = "0.19.1"
URL = f"https://registry.npmjs.org/katex/-/katex-{VERSION}.tgz"
# Publisher metadata read from registry.npmjs.org/katex/0.19.1 on 2026-11-20.
INTEGRITY = "jG8uKntjSEcm2EpQOh0XturpPuuC9r3Sq5HLHdsFdWZT27E672SF19QEi+of0/YeOy15lDgRhKvr5614uRrEfA=="
DESTINATION = Path(__file__).resolve().parents[1] / "assets/vendor/katex"


def main():
    request = urllib.request.Request(URL, headers={"User-Agent": "Lectern-development/0.1"})
    with urllib.request.urlopen(request, timeout=60) as response:
        archive = response.read(10_000_001)
    if len(archive) > 10_000_000:
        raise RuntimeError("Unexpectedly large KaTeX archive; nothing installed")
    if hashlib.sha512(archive).digest() != base64.b64decode(INTEGRITY, validate=True):
        raise RuntimeError("KaTeX archive checksum mismatch; nothing installed")

    selected = {}
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as bundle:
        for member in bundle.getmembers():
            name = member.name
            target = None
            if name in ("package/dist/katex.min.css", "package/dist/katex.min.js"):
                target = name.removeprefix("package/dist/")
            elif name == "package/LICENSE":
                target = "LICENSE"
            elif re.fullmatch(r"package/dist/fonts/KaTeX_[A-Za-z0-9-]+\.(woff2?|ttf)", name):
                target = name.removeprefix("package/dist/")
            if target is not None:
                if not member.isfile() or member.size > 2_000_000:
                    raise RuntimeError(f"Unexpected distribution entry: {name}")
                if target in selected:
                    raise RuntimeError(f"Duplicate distribution entry: {name}")
                with bundle.extractfile(member) as source:
                    selected[target] = source.read()

    required = {"LICENSE", "katex.min.css", "katex.min.js", "fonts/KaTeX_Main-Regular.woff2"}
    if not required.issubset(selected):
        raise RuntimeError("Incomplete distribution; nothing installed")
    # Verify all files before writing anything; refuse to overwrite differing files.
    for name, data in selected.items():
        path = DESTINATION / name
        if path.exists() and path.read_bytes() != data:
            raise RuntimeError(f"Existing file differs: {path}; review before replacing")
    for name, data in selected.items():
        path = DESTINATION / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    provenance = {
        "name": "katex", "version": VERSION, "license": "MIT", "source": URL,
        "integrity": "sha512-" + INTEGRITY,
        "files": {name: hashlib.sha256(data).hexdigest() for name, data in sorted(selected.items())},
    }
    (DESTINATION / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(f"Bundled KaTeX {VERSION}: {len(selected)} verified files, including fonts and MIT license.")


if __name__ == "__main__":
    main()
