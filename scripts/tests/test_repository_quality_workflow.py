import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class RepositoryQualityWorkflowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.workflow = (ROOT / ".github/workflows/ci-guard.yml").read_text(encoding="utf-8")

    def test_guard_installs_and_runs_all_b9_checks(self):
        for command in (
            "typos==1.53.0",
            "editorconfig-checker",
            "markdownlint-cli@0.50.1",
            "markdown-link-check@3.15.0",
            "check_prohibited_patterns.py",
        ):
            with self.subTest(command=command):
                self.assertIn(command, self.workflow)

    def test_guard_retains_ownership_and_changed_file_hygiene(self):
        self.assertIn("python scripts/check_ownership.py", self.workflow)
        self.assertIn("python scripts/check_repo_hygiene.py", self.workflow)
        self.assertIn("PR_TITLE", self.workflow)
        self.assertIn("--files /tmp/changed-files", self.workflow)
        self.assertIn("--commits /tmp/commit-messages", self.workflow)

    def test_editorconfig_and_gitignore_cover_existing_conventions(self):
        editorconfig = (ROOT / ".editorconfig").read_text(encoding="utf-8")
        gitignore = (ROOT / ".gitignore").read_text(encoding="utf-8")
        self.assertIn("[*.py]\nindent_size = 4", editorconfig)
        for pattern in ("temp/", "misc/", "old/", "*.orig", "*.bak"):
            with self.subTest(pattern=pattern):
                self.assertIn(pattern, gitignore.splitlines())


if __name__ == "__main__":
    unittest.main()
