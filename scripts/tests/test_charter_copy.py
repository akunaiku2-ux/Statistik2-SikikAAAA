import hashlib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
MASTER_PROMPT = ROOT / "docs/agent-platform/MASTER-PROMPT.md"
CHARTER_COPY = ROOT / "docs/CHARTER.md"
MASTER_PROMPT_SHA256 = "4f1b5f614ec75410c84ceb68e2a3c2be1dc113ee18346a0563c144e7bf507bec"


class CharterCopyTests(unittest.TestCase):
    def test_master_prompt_matches_the_uploaded_source_digest(self):
        actual = hashlib.sha256(MASTER_PROMPT.read_bytes()).hexdigest()
        self.assertEqual(
            actual,
            MASTER_PROMPT_SHA256,
            "docs/agent-platform/MASTER-PROMPT.md must remain byte-identical to the uploaded master prompt",
        )

    def test_charter_is_an_exact_copy_of_master_prompt_part_a(self):
        master = MASTER_PROMPT.read_text(encoding="utf-8")
        start_marker = "# BAGIAN A — KESEPAKATAN BERSAMA"
        end_marker = "# BAGIAN B — INSTRUKSI KERJA KHUSUS AGEN-3"
        self.assertIn(start_marker, master)
        self.assertIn(end_marker, master)
        start = master.index(start_marker)
        end = master.index(end_marker, start)
        expected = master[start:end]
        actual = CHARTER_COPY.read_text(encoding="utf-8")
        self.assertEqual(
            actual,
            expected,
            "docs/CHARTER.md must remain byte-for-byte identical to Part A of the saved master prompt",
        )


if __name__ == "__main__":
    unittest.main()
