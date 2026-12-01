#!/usr/bin/env python3
"""Verify the copied kit source and copier against pinned attitudes main blobs."""
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / 'ui-kit/upstream.json').read_text())
for name, expected in manifest['sha256'].items():
    actual = hashlib.sha256((root / name).read_bytes()).hexdigest()
    if actual != expected:
        raise SystemExit(f'{name} differs from attitudes {manifest["commit"]}')
print(f'UI kit source matches attitudes {manifest["commit"][:8]}')
