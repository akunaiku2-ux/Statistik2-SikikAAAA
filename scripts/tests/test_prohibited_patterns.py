import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "platform_prohibited_patterns", ROOT / "scripts/check_prohibited_patterns.py"
)
scanner = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = scanner
SPEC.loader.exec_module(scanner)


class ProhibitedPatternTests(unittest.TestCase):
    def test_emoji_detection_excludes_text_diagrams_and_arrows(self):
        self.assertTrue(scanner.is_emoji(chr(0x1F680)))
        self.assertTrue(scanner.is_emoji(chr(0x2705)))
        self.assertFalse(scanner.is_emoji("─"))
        self.assertFalse(scanner.is_emoji("→"))
        self.assertFalse(scanner.is_emoji("é"))

    def test_unlinked_marker_fails_but_issue_reference_passes(self):
        marker = "TO" "DO"
        self.assertEqual(len(scanner.scan_text("src/example.py", marker + ": fix")), 1)
        self.assertEqual(scanner.scan_text("src/example.py", marker + ": fix #123"), [])
        self.assertEqual(
            scanner.scan_text("src/example.py", marker + ": see /issues/456"), []
        )

    def test_markdown_inline_reference_is_not_an_actionable_comment(self):
        marker = "TO" "DO"
        self.assertEqual(scanner.scan_text("docs/example.md", "Use `" + marker + "` here"), [])
        self.assertEqual(len(scanner.scan_text("docs/example.md", marker + " without a link")), 1)

    def test_ledger_status_rows_are_not_source_todos(self):
        marker = "TO" "DO"
        row = "| P-001 | Task | Description | " + marker + " | Evidence |"
        self.assertEqual(scanner.scan_text("docs/progress/platform/LEDGER.md", row), [])
        self.assertEqual(
            len(scanner.scan_text("src/example.py", row)),
            1,
        )

    def test_artifact_paths_cover_backups_and_generic_directories(self):
        self.assertEqual(scanner.prohibited_artifact("src/example.orig"), "backup artifact")
        self.assertEqual(scanner.prohibited_artifact("src/example.BAK"), "backup artifact")
        for path in ("temp/example.txt", "src/misc/example.txt", "old/example.txt"):
            self.assertEqual(scanner.prohibited_artifact(path), "prohibited directory")
        self.assertIsNone(scanner.prohibited_artifact("src/template/example.txt"))
        self.assertIsNone(scanner.prohibited_artifact("src/temporary/example.txt"))

    def test_nul_separated_commit_log_is_scanned(self):
        marker = "TO" "DO"
        message = "subject\n\n" + marker + ": fix\n"
        log = "a" * 40 + "\0" + message + "\0\n"
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "commits"
            path.write_text(log, encoding="utf-8")
            findings = scanner.scan_commit_log(path)
        self.assertEqual(len(findings), 1)
        self.assertIn("a" * 40, findings[0].path)

    def test_changed_file_scope_still_checks_worktree_artifacts(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src/good.py").write_text("value = 1\n", encoding="utf-8")
            (root / "temp").mkdir()
            (root / "temp/leftover.txt").write_text("leftover\n", encoding="utf-8")
            changed = root / "changed"
            changed.write_text("src/good.py\n", encoding="utf-8")
            findings = scanner.run(root, changed, None)
        self.assertEqual(len(findings), 1)
        self.assertEqual(findings[0].kind, "prohibited directory")
        self.assertEqual(findings[0].path, "temp/leftover.txt")


if __name__ == "__main__":
    unittest.main()
