import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class RepositoryGovernanceTests(unittest.TestCase):
    def test_required_governance_files_exist(self):
        required = (
            ".editorconfig",
            ".gitignore",
            "CONTRIBUTING.md",
            "SECURITY.md",
            "CHANGELOG.md",
            ".github/ISSUE_TEMPLATE/bug_report.md",
            ".github/ISSUE_TEMPLATE/feature_request.md",
            ".github/pull_request_template.md",
        )
        for name in required:
            with self.subTest(path=name):
                self.assertTrue((ROOT / name).is_file(), name)

    def test_platform_ownership_includes_v2_and_root_files(self):
        policy = (ROOT / ".github/ownership.yml").read_text(encoding="utf-8")
        for pattern in (
            '".editorconfig"',
            '".gitignore"',
            '"SECURITY.md"',
            '"CHANGELOG.md"',
            '"docs/agents/platform/**"',
            '"docs/progress/platform/**"',
        ):
            with self.subTest(pattern=pattern):
                self.assertIn(pattern, policy)

    def test_templates_request_evidence_and_risk(self):
        bug = (ROOT / ".github/ISSUE_TEMPLATE/bug_report.md").read_text(encoding="utf-8")
        feature = (ROOT / ".github/ISSUE_TEMPLATE/feature_request.md").read_text(encoding="utf-8")
        pull_request = (ROOT / ".github/pull_request_template.md").read_text(encoding="utf-8")
        for text in (bug, feature, pull_request):
            self.assertIn("Bukti", text)
            self.assertIn("risiko", text.lower())
            self.assertIn("ID tugas", text)

    def test_gitignore_covers_generated_and_signing_artifacts(self):
        ignore = (ROOT / ".gitignore").read_text(encoding="utf-8")
        for pattern in ("target/", "build/", ".gradle/", "*.so", "*.apk", "*.jks", "*.keystore", "__pycache__/"):
            with self.subTest(pattern=pattern):
                self.assertIn(pattern, ignore.splitlines())


if __name__ == "__main__":
    unittest.main()
