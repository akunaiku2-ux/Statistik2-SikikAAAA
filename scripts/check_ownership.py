#!/usr/bin/env python3
"""Fail an agent-prefixed PR when changed paths escape its Charter allowlist."""
from __future__ import annotations

import fnmatch
import os
import subprocess
import sys
from pathlib import Path

try:
    import yaml
except ImportError as exc:
    raise SystemExit("PyYAML is required by ci-guard") from exc

branch = os.environ.get("HEAD_REF", "")
base = os.environ["BASE_SHA"]
head = os.environ["HEAD_SHA"]
agent = branch.split("/", 1)[0]
if agent not in {"agent-core", "agent-app", "agent-platform"}:
    print(f"Ownership check: unrestricted non-agent branch {branch!r}")
    raise SystemExit(0)

policy = yaml.safe_load(Path(".github/ownership.yml").read_text(encoding="utf-8"))
patterns = policy["agents"][agent]
allowed = [p for p in patterns if not p.startswith("!")]
denied = [p[1:] for p in patterns if p.startswith("!")]
changed = subprocess.check_output(
    ["git", "diff", "--name-only", f"{base}...{head}"], text=True
).splitlines()
violations = []
for path in changed:
    is_allowed = any(fnmatch.fnmatchcase(path, pat) for pat in allowed)
    is_denied = any(fnmatch.fnmatchcase(path, pat) for pat in denied)
    if not is_allowed or is_denied:
        violations.append(path)
if violations:
    print(f"Ownership violation for {branch}:")
    for path in violations:
        print(f"  - {path}")
    print("Move the change to an owned-path branch. Open an Issue for the owning agent "
          "(for:core, for:app, or for:platform) with reproduction and expected outcome.")
    raise SystemExit(1)
print(f"Ownership OK: {len(changed)} changed path(s) within {agent} allowlist.")
