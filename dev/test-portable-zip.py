#!/usr/bin/env python3
"""Independently verify/extract a generated Lectern ZIP with Python's stdlib."""
import hashlib
import json
import pathlib
import sys
import zipfile

archive = pathlib.Path(sys.argv[1]).resolve()
target = archive.parent / ('extracted-' + archive.stem)
if target.exists():
    raise SystemExit('Choose a fresh generated fixture (extraction target exists)')
with zipfile.ZipFile(archive) as z:
    names = z.namelist()
    assert len(names) <= 10002
    assert sum(i.file_size for i in z.infolist()) <= 264 * 1024**2 + 1024
    assert len(names) == len(set(names)), 'Duplicate members'
    for item in z.infolist():
        path = pathlib.PurePosixPath(item.filename)
        assert path.parts[0] == 'Lectern project' and '..' not in path.parts
        assert not path.is_absolute() and '\\' not in item.filename
        assert item.compress_type == zipfile.ZIP_STORED and item.file_size <= 256 * 1024**2
        assert item.external_attr >> 28 != 0xA, 'Unexpected symlink'
    assert z.testzip() is None, 'ZIP CRC check failed'
    deck = json.loads(z.read('Lectern project/deck.json'))
    for asset in deck['assets']:
        assert asset['source']['kind'] == 'owned'
        assert 'Lectern project/' + asset['source']['path'] in names
    expected = archive.parent / 'expected-deck.json'
    if expected.exists():
        original = json.loads(expected.read_text())
        for key in original:
            if key != 'assets':
                assert deck[key] == original[key], key
        assert {a['id'] for a in deck['assets']} == {a['id'] for a in original['assets']}
        for a, b in zip(deck['assets'], original['assets']):
            assert a['id'] == b['id'] and a['media_type'] == b['media_type']
            source = b['source']
            if source['kind'] == 'external':
                path = pathlib.Path(source['path'])
                # Rust tests may record the container's /workspace alias.
                assert archive.parent.name in path.parts, 'Expected a generated fixture source'
                index = path.parts.index(archive.parent.name)
                path = archive.parent.joinpath(*path.parts[index + 1:])
                if not path.exists():
                    path = path.parent.with_name(path.parent.name + '-unavailable') / path.name
            else:
                path = archive.parent / original['title'] / source['path']
            assert hashlib.sha256(z.read('Lectern project/' + a['source']['path'])).digest() == hashlib.sha256(path.read_bytes()).digest(), a['id']
    z.extractall(target)
print('PORTABLE ZIP CRC/STRUCTURE/EXTRACTION PASSED: ' + str(target / 'Lectern project'))
