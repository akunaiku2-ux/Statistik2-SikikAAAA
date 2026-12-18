#!/usr/bin/env python3
"""Fail-closed validator for the APP-produced Gradle runtime license report."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

ALLOWED_SPDX = {
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "MPL-2.0",
    "BSL-1.0",
    "Zlib",
    "ISC",
    "Unicode-3.0",
}


def audit_report(report: dict[str, Any]) -> int:
    """Validate every component and return the number of audited dependencies."""
    components = report.get("components")
    if not isinstance(components, list) or not components:
        raise ValueError("report must contain a non-empty 'components' array")

    seen: set[tuple[str, str, str]] = set()
    errors: list[str] = []
    for index, component in enumerate(components):
        prefix = f"components[{index}]"
        if not isinstance(component, dict):
            errors.append(f"{prefix} must be an object")
            continue

        coordinates: list[str] = []
        for key in ("group", "name", "version"):
            value = component.get(key)
            if not isinstance(value, str) or not value.strip():
                errors.append(f"{prefix}.{key} is missing or empty")
                coordinates.append("")
            else:
                coordinates.append(value.strip())

        if all(coordinates):
            coordinate = tuple(coordinates)
            if coordinate in seen:
                errors.append(f"{prefix} duplicates dependency {':'.join(coordinate)}")
            seen.add(coordinate)

        licenses = component.get("licenses")
        if not isinstance(licenses, list) or not licenses:
            errors.append(f"{prefix}.licenses must be a non-empty array of SPDX identifiers")
            continue

        declared_licenses: list[str] = []
        for license_id in licenses:
            if not isinstance(license_id, str) or not license_id.strip():
                errors.append(f"{prefix}.licenses contains a missing/invalid identifier")
            else:
                declared_licenses.append(license_id.strip())

        # Multiple license entries in Maven metadata may represent alternatives.
        # Never infer a choice: require the producer to state the exact license
        # selected for this distribution. A single declared license remains
        # backward-compatible with the original report contract.
        selected_license = component.get("selected_license")
        if selected_license is None:
            if len(declared_licenses) == 1:
                selected_license = declared_licenses[0]
            elif len(declared_licenses) > 1:
                errors.append(
                    f"{prefix}.selected_license is required when multiple license alternatives are declared"
                )
        elif not isinstance(selected_license, str) or not selected_license.strip():
            errors.append(f"{prefix}.selected_license must be a non-empty SPDX identifier")
        else:
            selected_license = selected_license.strip()

        if isinstance(selected_license, str) and selected_license:
            if selected_license not in declared_licenses:
                errors.append(
                    f"{prefix}.selected_license {selected_license!r} is not present in .licenses"
                )
            elif selected_license not in ALLOWED_SPDX:
                errors.append(
                    f"{prefix} ({':'.join(coordinates)}) selects non-allowlisted license "
                    f"{selected_license!r}; allowed: {', '.join(sorted(ALLOWED_SPDX))}"
                )

    if errors:
        raise ValueError("\n".join(errors))
    return len(components)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", dest="json_path", required=True, type=Path)
    parser.add_argument("--markdown", dest="markdown_path", required=True, type=Path)
    args = parser.parse_args()

    if not args.json_path.is_file() or args.json_path.stat().st_size == 0:
        parser.error(f"license JSON report is missing or empty: {args.json_path}")
    if not args.markdown_path.is_file() or args.markdown_path.stat().st_size == 0:
        parser.error(f"human-readable THIRD_PARTY_LICENSES report is missing or empty: {args.markdown_path}")

    try:
        report = json.loads(args.json_path.read_text(encoding="utf-8"))
        if not isinstance(report, dict):
            raise ValueError("top-level report must be a JSON object")
        count = audit_report(report)
    except (json.JSONDecodeError, UnicodeDecodeError, ValueError) as exc:
        parser.exit(1, f"Gradle license audit FAILED: {exc}\n")

    print(f"Gradle license audit PASSED: {count} dependencies; all SPDX identifiers are Charter A.9 allowlisted.")
    print(f"Machine-readable report: {args.json_path}")
    print(f"Human-readable report: {args.markdown_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
