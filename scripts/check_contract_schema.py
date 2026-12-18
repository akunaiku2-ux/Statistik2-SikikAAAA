#!/usr/bin/env python3
"""Validate the checked-in StatForge v1 JSON Schema contract definitions."""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "contracts/v1/statforge.schema.json"
SCHEMA_DIR = ROOT / "contracts/v1"


def main() -> int:
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    schema_paths = sorted(SCHEMA_DIR.glob("*.schema.json"))
    if not schema_paths:
        raise AssertionError("no JSON Schema files found under contracts/v1")
    for path in schema_paths:
        loaded = json.loads(path.read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(loaded)
        print(f"Schema OK: {path.relative_to(ROOT)}")
    Draft202012Validator.check_schema(schema)

    # Positive and negative smoke checks exercise representative Charter definitions.
    valid_request = {
        "contract": "1.0",
        "method_id": "general.reg.ols",
        "dataset_id": "sample.panel_econ_did",
        "profile": "neutral",
        "roles": {"dependent": ["y"], "predictors": ["x1", "x2"]},
        "options": {},
        "seed": 42,
    }
    Draft202012Validator(schema["$defs"]["request"]).validate(valid_request)
    invalid_request = {**valid_request, "profile": "unknown"}
    if not list(Draft202012Validator(schema["$defs"]["request"]).iter_errors(invalid_request)):
        raise AssertionError("invalid profile unexpectedly passed request schema")

    valid_error = {
        "code": "E_METHOD_NOT_IMPLEMENTED",
        "message_id": "Metode belum tersedia",
        "message_en": "Method is not implemented",
        "suggested_actions": [],
        "details": {},
        "technical": "",
    }
    Draft202012Validator(schema["$defs"]["error"]).validate(valid_error)

    valid_poll = {"state": "running", "progress": 25, "stage": "estimating"}
    Draft202012Validator(schema["$defs"]["jobPoll"]).validate(valid_poll)

    fixture_schema = json.loads((SCHEMA_DIR / "oracle-fixture.schema.json").read_text(encoding="utf-8"))
    fixture_paths = sorted((ROOT / "tools/oracle_r/fixtures").rglob("*.json")) if (ROOT / "tools/oracle_r/fixtures").exists() else []
    fixture_validator = Draft202012Validator(fixture_schema)
    for fixture_path in fixture_paths:
        fixture_validator.validate(json.loads(fixture_path.read_text(encoding="utf-8")))
        print(f"Fixture OK: {fixture_path.relative_to(ROOT)}")
    print(f"Validated {len(schema_paths)} JSON Schema document(s) and {len(fixture_paths)} oracle fixture(s).")
    print("Contract smoke checks: request valid/invalid, error, job poll")
    print("NOTE: no live Rust engine output was available; runtime contract conformance is not claimed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
