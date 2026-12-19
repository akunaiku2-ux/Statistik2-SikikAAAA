#!/usr/bin/env python3
"""Validate the checked-in StatForge v1 JSON Schema contract definitions."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "contracts/v1/statforge.schema.json"
SCHEMA_DIR = ROOT / "contracts/v1"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--fixtures-dir",
        type=Path,
        default=None,
        help="Validate an explicit oracle fixture directory and require at least one JSON file.",
    )
    args = parser.parse_args()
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

    valid_engine_info = {
        "engine_version": "0.1.0",
        "contract_version": "1.0",
        "git_sha": "unknown",
        "methods_implemented": ["general.descriptives.summary"],
        "methods_planned": ["general.reg.ols"],
    }
    Draft202012Validator(schema["$defs"]["engineInfo"]).validate(valid_engine_info)
    invalid_engine_info = {**valid_engine_info, "contract_version": "2.0"}
    if not list(
        Draft202012Validator(schema["$defs"]["engineInfo"]).iter_errors(invalid_engine_info)
    ):
        raise AssertionError("invalid contract_version unexpectedly passed engineInfo schema")

    valid_catalog_method = {
        "id": "general.reg.ols",
        "tier": "general",
        "family": "regression",
        "title_id": "Regresi linear OLS",
        "title_en": "Ordinary least squares regression",
        "description_id": "Estimasi regresi linear.",
        "description_en": "Linear regression estimation.",
        "status": "implemented",
        "profiles_supported": ["neutral", "spss"],
        "slots": [],
        "options": [],
        "references": [],
        "supports_canvas": False,
    }
    valid_catalog = {"contract": "1.0", "methods": [valid_catalog_method]}
    Draft202012Validator(schema["$defs"]["catalog"]).validate(valid_catalog)
    invalid_catalog = {"contract": "1.0", "methods": [{k: v for k, v in valid_catalog_method.items() if k != "id"}]}
    if not list(Draft202012Validator(schema["$defs"]["catalog"]).iter_errors(invalid_catalog)):
        raise AssertionError("method without id unexpectedly passed catalog schema")

    registry_path = SCHEMA_DIR / "method-registry.json"
    method_registry = json.loads(registry_path.read_text(encoding="utf-8"))
    registry_validator = Draft202012Validator(schema["$defs"]["methodRegistry"])
    registry_validator.validate(method_registry)
    invalid_registry = {
        **method_registry,
        "methods": [*method_registry["methods"], method_registry["methods"][0]],
    }
    if not list(registry_validator.iter_errors(invalid_registry)):
        raise AssertionError("duplicate method registry ID unexpectedly passed schema")
    print(f"Method registry OK: {len(method_registry['methods'])} Charter A.8 IDs")

    fixture_schema = json.loads((SCHEMA_DIR / "oracle-fixture.schema.json").read_text(encoding="utf-8"))
    fixture_root = args.fixtures_dir if args.fixtures_dir is not None else ROOT / "tools/oracle_r/fixtures"
    fixture_paths = sorted(fixture_root.rglob("*.json")) if fixture_root.exists() else []
    if args.fixtures_dir is not None and not fixture_paths:
        raise AssertionError(f"no oracle fixtures found under explicit directory {fixture_root}")
    fixture_validator = Draft202012Validator(fixture_schema)
    for fixture_path in fixture_paths:
        fixture_validator.validate(json.loads(fixture_path.read_text(encoding="utf-8")))
        try:
            display_path = fixture_path.relative_to(ROOT)
        except ValueError:
            # Development dispatches isolate fixtures under runner.temp, outside ROOT.
            display_path = fixture_path
        print(f"Fixture OK: {display_path}")
    print(f"Validated {len(schema_paths)} JSON Schema document(s) and {len(fixture_paths)} oracle fixture(s).")
    print("Contract smoke checks: request valid/invalid, error, job poll, engine info, catalog, method registry")
    print("NOTE: schema self-checks only; live engine output is validated by qa/contract-tests + scripts/validate_engine_outputs.py in CI.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
