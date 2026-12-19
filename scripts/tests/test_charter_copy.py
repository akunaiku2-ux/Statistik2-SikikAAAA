import hashlib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
MASTER_PROMPT = ROOT / "docs/agent-platform/MASTER-PROMPT.md"
CHARTER_COPY = ROOT / "docs/CHARTER.md"
V2_PLATFORM_PROMPT = ROOT / "docs/agents/platform/MASTER_PROMPT.md"
V2_CORE_PROMPT = ROOT / "docs/agents/core/MASTER_PROMPT.md"
MASTER_PROMPT_SHA256 = "4f1b5f614ec75410c84ceb68e2a3c2be1dc113ee18346a0563c144e7bf507bec"
V2_PLATFORM_PROMPT_SHA256 = "8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a"
V2_PART_A_SHA256 = "f670e58426277f117bdd5e40ad691801ba305dd9d2ca3753191aeb5360ded182"


def v2_part_a(path):
    text = path.read_text(encoding="utf-8")
    start_marker = "# BAGIAN A — KESEPAKATAN BERSAMA"
    start = text.index(start_marker)
    end = text.find("\n# BAGIAN B", start)
    if end == -1:
        raise AssertionError(f"{path} has no following Bagian B marker")
    # Preserve the newline before Bagian B, matching the legacy exact-copy test.
    end += 1
    return text[start:end].encode("utf-8")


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

    def test_v2_platform_prompt_matches_uploaded_source_digest(self):
        actual = hashlib.sha256(V2_PLATFORM_PROMPT.read_bytes()).hexdigest()
        self.assertEqual(actual, V2_PLATFORM_PROMPT_SHA256)

    def test_v2_core_and_platform_part_a_are_byte_identical(self):
        core = v2_part_a(V2_CORE_PROMPT)
        platform = v2_part_a(V2_PLATFORM_PROMPT)
        self.assertEqual(
            core,
            platform,
            "CORE and PLATFORM v2 Part A must remain identical for the shared Charter handoff",
        )
        self.assertEqual(hashlib.sha256(platform).hexdigest(), V2_PART_A_SHA256)


if __name__ == "__main__":
    unittest.main()
