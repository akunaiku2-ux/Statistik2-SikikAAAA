#!/usr/bin/env python3
"""Convert Gradle License Report JSON to StatForge's fail-closed SPDX inventory."""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any

ALLOWED_SPDX = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0",
    "BSL-1.0", "Zlib", "ISC", "Unicode-3.0",
}
JNA = "net.java.dev.jna:jna"


def convert(raw_path: Path) -> list[dict[str, Any]]:
    raw = json.loads(raw_path.read_text(encoding="utf-8"))
    if not isinstance(raw, dict) or not isinstance(raw.get("dependencies"), list):
        raise ValueError("Gradle License Report must contain a dependencies array")
    components: list[dict[str, Any]] = []
    for index, dependency in enumerate(raw["dependencies"]):
        if not isinstance(dependency, dict):
            raise ValueError(f"dependencies[{index}] must be an object")
        coordinate = dependency.get("moduleName")
        if not isinstance(coordinate, str) or coordinate.count(":") != 1:
            raise ValueError(f"dependencies[{index}] has invalid moduleName: {coordinate!r}")
        group, name = coordinate.split(":", 1)
        version = dependency.get("moduleVersion")
        if not all(isinstance(value, str) and value.strip() for value in (group, name, version)):
            raise ValueError(f"dependencies[{index}] has missing group/name/version: {coordinate}")

        raw_licenses = dependency.get("moduleLicenses")
        if not isinstance(raw_licenses, list) or not raw_licenses:
            raise ValueError(f"No license metadata was resolved for {coordinate}:{version}")
        licenses: list[str] = []
        for license_entry in raw_licenses:
            license_name = license_entry.get("moduleLicense") if isinstance(license_entry, dict) else None
            if not isinstance(license_name, str) or not license_name.strip():
                raise ValueError(f"Invalid license metadata for {coordinate}:{version}: {license_entry!r}")
            license_id = license_name.strip()
            if license_id not in licenses:
                licenses.append(license_id)

        component: dict[str, Any] = {
            "group": group.strip(),
            "name": name.strip(),
            "version": version.strip(),
            "licenses": sorted(licenses),
        }
        if len(licenses) > 1:
            if coordinate == JNA:
                selected = "Apache-2.0"
                if selected not in licenses:
                    raise ValueError(f"JNA metadata does not declare required Apache-2.0 alternative: {licenses}")
            else:
                allowed = sorted(set(licenses) & ALLOWED_SPDX)
                if len(allowed) != 1:
                    raise ValueError(
                        f"{coordinate}:{version} has multiple license alternatives and no unique allowlisted selection: {licenses}"
                    )
                selected = allowed[0]
            component["selected_license"] = selected
        components.append(component)

    if not components:
        raise ValueError("Resolved Android runtime dependency inventory is empty")
    components.sort(key=lambda item: (item["group"], item["name"], item["version"]))
    coordinates = [(item["group"], item["name"], item["version"]) for item in components]
    if len(coordinates) != len(set(coordinates)):
        raise ValueError("Gradle License Report contains duplicate dependency coordinates")
    for item in components:
        licenses = item["licenses"]
        selected = item.get("selected_license", licenses[0] if len(licenses) == 1 else None)
        if selected not in ALLOWED_SPDX:
            raise ValueError(
                f"{item['group']}:{item['name']}:{item['version']} selects non-allowlisted license {selected!r}; "
                f"allowed: {', '.join(sorted(ALLOWED_SPDX))}"
            )
    return components


def write_report(components: list[dict[str, Any]], output_dir: Path) -> None:
    output_dir.mkdir(parents=True, exist_ok=True)
    json_path = output_dir / "THIRD_PARTY_LICENSES.json"
    markdown_path = output_dir / "THIRD_PARTY_LICENSES.md"
    json_path.write_text(
        json.dumps({"components": components}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    lines = [
        "# StatForge Android runtime dependencies",
        "",
        "Generated from the release runtime dependency graph by Gradle License Report.",
        "Unknown, missing, duplicate, or non-allowlisted selections fail the release audit.",
        "",
        "| Dependency | Version | Declared SPDX license(s) | Selected for APK |",
        "|---|---:|---|---|",
    ]
    for component in components:
        licenses = ", ".join(component["licenses"])
        selected = component.get("selected_license", "(single declared license)")
        lines.append(
            f"| `{component['group']}:{component['name']}` | `{component['version']}` | {licenses} | {selected} |"
        )
    markdown = "\n".join(lines) + "\n"
    markdown_path.write_text(markdown, encoding="utf-8")
    summary_value = os.environ.get("GITHUB_STEP_SUMMARY")
    summary = Path(summary_value) if summary_value else None
    if summary:
        with summary.open("a", encoding="utf-8") as stream:
            stream.write(markdown)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: format_third_party_licenses.py RAW_JSON OUTPUT_DIR", file=sys.stderr)
        return 2
    try:
        components = convert(Path(sys.argv[1]))
        write_report(components, Path(sys.argv[2]))
    except (OSError, json.JSONDecodeError, ValueError) as error:
        message = str(error)
        print(f"::error title=Gradle runtime license report::{message.replace('%', '%25').replace(chr(10), '%0A')}")
        print(f"Gradle runtime license report failed: {message}", file=sys.stderr)
        return 1
    print(f"Wrote {len(components)} runtime dependencies to {sys.argv[2]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
