import json
import re
import subprocess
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


if __name__ == "__main__":
    unittest.main()
