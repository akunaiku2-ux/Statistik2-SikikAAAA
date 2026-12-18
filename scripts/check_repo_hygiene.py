#!/usr/bin/env python3
"""Basic changed-file secret-pattern and size guard; never prints matched values."""
from __future__ import annotations

import re
import sys
from pathlib import Path

paths_file = Path(sys.argv[1])
patterns = [
    ("GitHub token", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b")),
    ("AWS access key", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("private key", re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----")),
    ("generic credential assignment", re.compile(r"(?i)\b(password|passwd|secret|api[_-]?key)\s*[:=]\s*['\"][^'\"]{12,}")),
]
failed = False
for raw in paths_file.read_text(encoding="utf-8").splitlines():
    path = Path(raw)
    if not path.exists() or not path.is_file():
        continue
    if path.stat().st_size > 1_000_000:
        print(f"File exceeds 1 MB limit: {raw}")
        failed = True
        continue
    try:
        content = path.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        continue
    for label, pattern in patterns:
        if pattern.search(content):
            print(f"Possible {label} detected in {raw}; value suppressed.")
            failed = True
if failed:
    raise SystemExit(1)
print("Repository hygiene OK: no matching secret patterns or oversized changed files.")
