import unittest
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from check_gradle_licenses import audit_report


def component(license_id="MIT", name="example"):
    return {
        "group": "org.example",
        "name": name,
        "version": "1.0.0",
        "licenses": [license_id],
    }


class GradleLicenseAuditTests(unittest.TestCase):
    def test_allowlisted_license_passes(self):
        self.assertEqual(audit_report({"components": [component("Apache-2.0")]}), 1)

    def test_all_charter_allowlist_entries_pass(self):
        allowed = [
            "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause",
            "MPL-2.0", "BSL-1.0", "Zlib", "ISC", "Unicode-3.0",
        ]
        report = {"components": [component(item, f"lib-{index}") for index, item in enumerate(allowed)]}
        self.assertEqual(audit_report(report), len(allowed))

    def test_gpl_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "GPL-3.0-only"):
            audit_report({"components": [component("GPL-3.0-only")]})

    def test_unknown_license_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "Custom-License"):
            audit_report({"components": [component("Custom-License")]})

    def test_missing_license_metadata_is_rejected(self):
        entry = component()
        entry["licenses"] = []
        with self.assertRaisesRegex(ValueError, "non-empty array"):
            audit_report({"components": [entry]})

    def test_dual_license_requires_explicit_selection(self):
        entry = component()
        entry["licenses"] = ["LGPL-2.1-or-later", "Apache-2.0"]
        with self.assertRaisesRegex(ValueError, "selected_license is required"):
            audit_report({"components": [entry]})

    def test_dual_license_accepts_explicit_allowlisted_selection(self):
        entry = component()
        entry["licenses"] = ["LGPL-2.1-or-later", "Apache-2.0"]
        entry["selected_license"] = "Apache-2.0"
        self.assertEqual(audit_report({"components": [entry]}), 1)

    def test_selected_license_must_be_declared(self):
        entry = component()
        entry["licenses"] = ["Apache-2.0", "MIT"]
        entry["selected_license"] = "BSD-3-Clause"
        with self.assertRaisesRegex(ValueError, "is not present in .licenses"):
            audit_report({"components": [entry]})

    def test_selected_license_must_be_allowlisted(self):
        entry = component()
        entry["licenses"] = ["LGPL-2.1-or-later", "Apache-2.0"]
        entry["selected_license"] = "LGPL-2.1-or-later"
        with self.assertRaisesRegex(ValueError, "selects non-allowlisted license"):
            audit_report({"components": [entry]})

    def test_empty_component_list_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "non-empty 'components'"):
            audit_report({"components": []})

    def test_duplicate_dependency_is_rejected(self):
        entry = component()
        with self.assertRaisesRegex(ValueError, "duplicates dependency"):
            audit_report({"components": [entry, entry.copy()]})

    def test_missing_coordinates_are_rejected(self):
        entry = component()
        del entry["version"]
        with self.assertRaisesRegex(ValueError, "version is missing"):
            audit_report({"components": [entry]})


if __name__ == "__main__":
    unittest.main()
