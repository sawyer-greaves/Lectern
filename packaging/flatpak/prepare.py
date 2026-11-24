#!/usr/bin/env python3
"""Prepare local offline source inputs only. Never build, test or run Lectern."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tomllib
import uuid

ROOT = Path(__file__).resolve().parents[2]
PACKAGING = ROOT / "packaging/flatpak"
APP_ID = "io.github.sawyer_greaves.Lectern"
TREES = ("src", "assets", "examples", "tests", "docs", "packaging/flatpak")
FILES = ("Cargo.toml", "Cargo.lock", "build.rs", "README.md", "LICENSE", "LICENSING.md")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def input_files():
    paths = [ROOT / name for name in FILES]
    for name in TREES:
        paths.extend(p for p in (ROOT / name).rglob("*") if p.is_file())
    result = {}
    for p in sorted(set(paths)):
        if "__pycache__" in p.parts or p.suffix == ".pyc":
            continue
        if p.is_symlink() or not p.is_relative_to(ROOT) or p.resolve() != p:
            raise RuntimeError(f"Refusing symlink or external source: {p}")
        result[str(p.relative_to(ROOT))] = digest(p.read_bytes())
    return result


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def prepare():
    before = input_files()
    cache = ROOT / ".cache/flatpak"
    downloads = cache / "downloads"
    archives = json.loads((PACKAGING / "pdf-sources.json").read_text())
    for record in archives:
        p = downloads / record["name"]
        if digest(p.read_bytes()) != record["sha256"]:
            raise RuntimeError(f"Cached archive checksum mismatch: {p}")
    output = cache / ("prepared-" + uuid.uuid4().hex[:12])
    source = output / "source"
    source.mkdir(parents=True)
    for name, expected in before.items():
        data = (ROOT / name).read_bytes()
        if digest(data) != expected:
            raise RuntimeError("Source changed during snapshot; rerun preparation")
        target = source / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)

    # This changes the private source copy, never the concurrent editor's files.
    main = source / "src/main.rs"
    text, count = re.subn(r'const APP_ID: &str = "[^"]+";',
                          f'const APP_ID: &str = "{APP_ID}";', main.read_text())
    if count != 1:
        raise RuntimeError("Application ID declaration changed; review before preparing")
    main.write_text(text)
    metadata = source / f"packaging/flatpak/{APP_ID}.metainfo.xml"
    text = metadata.read_text()
    version = tomllib.loads((source / "Cargo.toml").read_text())["package"]["version"]
    metadata.write_text(re.sub(r'<release version="[^"]+"', f'<release version="{version}"', text, count=1))

    # Reuse only cached crates in the existing rootless, offline build container.
    # cargo vendor reads dependency sources; it executes no crate build scripts.
    result = subprocess.run(
        ["bash", "dev/cargo.sh", "vendor", "--locked", "--versioned-dirs",
         str(source.relative_to(ROOT) / "vendor")], cwd=ROOT, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    (output / "vendor.log").write_text(result.stdout + result.stderr)
    if result.returncode:
        raise RuntimeError(f"Offline vendoring failed. Retain {output}/vendor.log; no downloads attempted")
    config = source / ".cargo/config.toml"
    config.parent.mkdir()
    config.write_text('[source.crates-io]\nreplace-with = "vendored-sources"\n'
                      '[source.vendored-sources]\ndirectory = "vendor"\n'
                      '[net]\noffline = true\n')
    licenses = []
    notices = []
    supplements = json.loads((PACKAGING / "upstream-notices.json").read_text())
    for crate in sorted((source / "vendor").iterdir()):
        package = tomllib.loads((crate / "Cargo.toml").read_text())["package"]
        files = [p for p in sorted(crate.rglob("*")) if p.is_file() and
                 p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"))]
        for p in files:
            notices.append(f"\n===== {crate.name}/{p.relative_to(crate)} =====\n" +
                           p.read_text(errors="replace"))
        supplement = None
        if not files:
            supplement = next((x for x in supplements if
                               x["name"] == package["name"] and x["version"] == package["version"]), None)
            if supplement is None:
                raise RuntimeError(f"License notice missing for {crate.name}; review upstream before distribution")
            vcs = json.loads((crate / ".cargo_vcs_info.json").read_text())
            data = (PACKAGING / supplement["path"]).read_bytes()
            if vcs["git"]["sha1"] != supplement["commit"] or digest(data) != supplement["sha256"]:
                raise RuntimeError(f"Supplemental notice provenance mismatch: {crate.name}")
            notices.append(f"\n===== {crate.name} upstream notice =====\n" + data.decode())
        licenses.append({"name": package["name"], "version": package["version"],
                         "license": package.get("license"),
                         "license_file": package.get("license-file"),
                         "notice_files": [str(p.relative_to(crate)) for p in files],
                         "supplemental_notice": supplement})
    write_json(source / "crate-licenses.json", licenses)
    (source / "third-party-licenses.txt").write_text("\n".join(notices))

    rust_location = Path(subprocess.check_output(
        ["flatpak", "info", "--show-location", "org.freedesktop.Sdk.Extension.rust-stable//26.08"], text=True).strip())
    rust_commit = subprocess.check_output(
        ["flatpak", "info", "--show-commit", "org.freedesktop.Sdk.Extension.rust-stable//26.08"], text=True).strip()
    if rust_location.name != rust_commit:
        raise RuntimeError("Rust SDK deployment changed while preparing notices")
    rust_notice = rust_location / "files/share/doc/rust/COPYRIGHT-library.html"
    if rust_notice.is_symlink() or not rust_notice.is_file() or rust_notice.stat().st_size > 4 * 1024 * 1024:
        raise RuntimeError("Missing or unexpected Rust standard-library copyright notice")
    rust_notice_bytes = rust_notice.read_bytes()
    target = source / "packaging/flatpak/licenses/rust-standard-library/COPYRIGHT-library.html"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(rust_notice_bytes)

    manifest = json.loads((PACKAGING / f"{APP_ID}.json").read_text())
    (output / "archives").mkdir()
    for record in archives:
        shutil.copyfile(downloads / record["name"], output / "archives" / record["name"])
        module = next(m for m in manifest["modules"] if m["sources"][0].get("url") == record["url"])
        module["sources"][0].pop("url")
        module["sources"][0]["path"] = "archives/" + record["name"]
        # Read selected notice files without extracting or executing upstream code.
        with tarfile.open(downloads / record["name"]) as archive:
            for member in archive:
                if member.name.count("/") != 1 or not member.isfile():
                    continue
                name = Path(member.name).name
                if name.startswith(("COPYING", "LICENSE")) or name in ("README", "README.md"):
                    target = source / "packaging/flatpak/licenses" / module["name"] / name
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(archive.extractfile(member).read())
    manifest["modules"][-1]["sources"][0]["path"] = "source"
    write_json(output / f"{APP_ID}.json", manifest)
    if input_files() != before:
        raise RuntimeError("Concurrent source changes detected; retain this incomplete snapshot and rerun")
    if subprocess.check_output(["flatpak", "info", "--show-commit", "org.freedesktop.Sdk.Extension.rust-stable//26.08"], text=True).strip() != rust_commit:
        raise RuntimeError("Rust SDK deployment changed during preparation")
    prepared = {str(p.relative_to(output)): digest(p.read_bytes())
                for p in sorted(output.rglob("*")) if p.is_file()}
    write_json(output / "preparation.json", {
        "created_utc": datetime.now(timezone.utc).isoformat(),
        "git_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "app_id": APP_ID, "source_inputs": before, "prepared_files": prepared,
        "sdk_commit": subprocess.check_output(["flatpak", "info", "--show-commit", "org.gnome.Sdk//51"], text=True).strip(),
        "rust_commit": rust_commit,
        "runtime_commit": subprocess.check_output(["flatpak", "info", "--show-commit", "org.gnome.Platform//51"], text=True).strip(),
        "rust_standard_library_notice_sha256": digest(rust_notice_bytes),
        "application_built": False, "application_tested": False})
    print(output)
    print(f"Prepared {len(licenses)} cached crates. No application build or tests executed.")


def check(path):
    path = path.resolve()
    record = json.loads((path / "preparation.json").read_text())
    changed = [name for name, sha in record["prepared_files"].items()
               if not (path / name).is_file() or digest((path / name).read_bytes()) != sha]
    actual = {str(p.relative_to(path)) for p in path.rglob("*") if p.is_file()}
    unexpected = actual - set(record["prepared_files"]) - {"preparation.json"}
    if changed or unexpected:
        raise RuntimeError(f"Prepared inputs changed: {changed}; added files: {sorted(unexpected)}")
    if input_files() != record["source_inputs"]:
        raise RuntimeError("Working source differs from prepared snapshot; rerun preparation after final features")
    for key, ref in [("runtime_commit", "org.gnome.Platform//51"), ("sdk_commit", "org.gnome.Sdk//51"),
                     ("rust_commit", "org.freedesktop.Sdk.Extension.rust-stable//26.08")]:
        current = subprocess.check_output(["flatpak", "info", "--show-commit", ref], text=True).strip()
        if current != record[key]:
            raise RuntimeError(f"{ref} changed since preparation; review and refresh inputs")
    print("Prepared source/checksums match. No application build, execution or tests performed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", type=Path, help="Check a prepared snapshot; never build")
    args = parser.parse_args()
    try:
        check(args.check) if args.check else prepare()
    except (RuntimeError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f"Preparation stopped: {error}\n")
