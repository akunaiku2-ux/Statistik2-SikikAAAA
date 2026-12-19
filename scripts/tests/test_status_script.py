import json
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class StatusScriptTests(unittest.TestCase):
    def test_missing_charter_label_filter_executes_with_jq(self):
        script = (ROOT / "scripts" / "status.sh").read_text(encoding="utf-8")
        match = re.search(r"missing=\$\(jq -r '([^']+)' <<<\"\$labels\"\)", script)
        self.assertIsNotNone(match, "status.sh missing-label jq filter was not found")
        expression = match.group(1)
        labels = [{"name": "for:core"}, {"name": "bug"}]
        result = subprocess.run(
            ["jq", "-r", expression],
            input=json.dumps(labels),
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), "for:app, for:platform")

    def test_v2_ledger_is_used_and_github_failures_stay_visible(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "scripts").mkdir()
            shutil.copy2(ROOT / "scripts" / "status.sh", root / "scripts" / "status.sh")
            (root / "docs" / "progress" / "platform").mkdir(parents=True)
            (root / "docs" / "progress" / "platform.md").write_text(
                "OLD_STALE_STATUS\n", encoding="utf-8"
            )
            (root / "docs" / "progress" / "platform" / "LEDGER.md").write_text(
                "# LEDGER\n"
                "- Keadaan antrean: **P-006 DONE; P-007 IN_PROGRESS**\n"
                "| ID | Tugas | Kriteria | Status | Bukti |\n"
                "|---|---|---|---|---|\n"
                "| P-007 | Charter dan STATUS | Pertahankan bukti jujur | IN_PROGRESS | audit |\n",
                encoding="utf-8",
            )
            fake_bin = root / "bin"
            fake_bin.mkdir()
            fake_gh = fake_bin / "gh"
            fake_gh.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
            fake_gh.chmod(0o755)
            subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
            environment = os.environ.copy()
            environment["PATH"] = str(fake_bin) + os.pathsep + environment["PATH"]
            result = subprocess.run(
                ["bash", "scripts/status.sh"],
                cwd=root,
                env=environment,
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            status = (root / "docs" / "STATUS.md").read_text(encoding="utf-8")
            self.assertIn("P-006 DONE; P-007 IN_PROGRESS", status)
            self.assertIn("- P-007 — Charter dan STATUS — IN_PROGRESS\n", status)
            self.assertNotIn("OLD_STALE_STATUS", status)
            self.assertIn("Run CI Oracle terbaru tidak dapat dibaca dari GitHub.", status)
            self.assertIn("Daftar issue tidak dapat dibaca dari GitHub.", status)
            self.assertIn("Daftar PR tidak dapat dibaca dari GitHub.", status)


if __name__ == "__main__":
    unittest.main()
