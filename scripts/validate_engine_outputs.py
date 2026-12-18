#!/usr/bin/env python3
"""Validate live engine JSON emitted by qa/contract-tests against Charter schemas.

Usage: validate_engine_outputs.py <emit-dir>

Reads engine_info.json, catalog.json, and session_probe.json produced by
`cargo run -p contract-tests -- --emit-dir <dir>` and validates them against
the derived Charter v1 JSON Schema (`contracts/v1/statforge.schema.json`).
This is the runtime half of ci-contract: schema self-checks live in
scripts/check_contract_schema.py, this script proves live engine output
conforms.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "contracts/v1/statforge.schema.json"


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    emit_dir = Path(sys.argv[1])
    if not emit_dir.is_dir():
        print(f"emit dir not found: {emit_dir}", file=sys.stderr)
        return 2

    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    defs = schema.get("$defs", {})

    failures = 0

    def check(file_name: str, def_name: str) -> None:
        nonlocal failures
        path = emit_dir / file_name
        if not path.is_file():
            print(f"FAIL {file_name}: missing (contract-tests must emit it)")
            failures += 1
            return
        if def_name not in defs:
            print(f"FAIL {file_name}: schema has no $defs/{def_name}")
            failures += 1
            return
        instance = json.loads(path.read_text(encoding="utf-8"))
        errors = sorted(
            Draft202012Validator(defs[def_name]).iter_errors(instance),
            key=lambda e: list(e.path),
        )
        if errors:
            for error in errors:
                where = "/".join(str(p) for p in error.path) or "<root>"
                print(f"FAIL {file_name} at {where}: {error.message}")
            failures += 1
        else:
            print(f"OK {file_name} conforms to $defs/{def_name}")

    check("engine_info.json", "engineInfo")
    check("catalog.json", "catalog")

    probe_path = emit_dir / "session_probe.json"
    if not probe_path.is_file():
        print("FAIL session_probe.json: missing")
        failures += 1
    else:
        probe = json.loads(probe_path.read_text(encoding="utf-8"))
        if probe.get("distinct") is not True or probe.get("non_empty") is not True:
            print(f"FAIL session_probe.json: unexpected probe {probe}")
            failures += 1
        else:
            print("OK session_probe.json reports distinct non-empty session ids")

    if failures:
        print(f"Engine output validation FAILED ({failures} problem(s)).")
        return 1
    print("Engine output validation passed against Charter v1 schemas.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
