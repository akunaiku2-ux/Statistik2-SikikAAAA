import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class AndroidPrVerificationWorkflowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.verifier = (ROOT / ".github/workflows/verify-android-pr.yml").read_text(
            encoding="utf-8"
        )
        cls.android = (ROOT / ".github/workflows/ci-android.yml").read_text(
            encoding="utf-8"
        )

    def test_verifier_validates_open_same_repository_source_and_uses_trusted_scripts(self):
        for text in (
            "workflow_dispatch:",
            "source_ref:",
            "gh api",
            "head.repo.full_name",
            "path: runner",
            "path: source",
            "steps.source.outputs.sha",
            "clean: false",
            "runner/scripts/verify_android_pr.sh",
            "runner/scripts/android_ci_diagnostics.py",
            "pull-requests: read",
            "FAILED/BLOCKED",
        ):
            with self.subTest(text=text):
                self.assertIn(text, self.verifier)
        self.assertNotIn("${{ secrets.", self.verifier)
        self.assertNotIn("secrets:", self.verifier)

    def test_ci_android_publishes_diagnostics_and_keeps_final_gate_closed(self):
        for text in (
            "id: license",
            "continue-on-error: true",
            "Publish Gradle license diagnostics",
            "Publish Android PR verification summary",
            "Enforce Android license and PR verification gates",
            "license gate remains closed",
            "scripts/verify_android_pr.sh",
            "scripts/android_ci_diagnostics.py",
        ):
            with self.subTest(text=text):
                self.assertIn(text, self.android)
        self.assertIn("issues: write", self.android)

    def test_verifier_runs_checks_independently_and_uploads_logs(self):
        for text in (
            "id: checks",
            "Generate and audit Gradle license report (diagnostic)",
            "TRUSTED_ROOT",
            "check_gradle_licenses.py",
            "Upload Android PR diagnostics",
            "android-pr-combined.log",
            "Publish Android PR license failure diagnostics",
            "Publish Android PR failure diagnostics",
            "Enforce Android PR verification gates",
            "--issue 77",
        ):
            with self.subTest(text=text):
                self.assertIn(text, self.verifier)


if __name__ == "__main__":
    unittest.main()
