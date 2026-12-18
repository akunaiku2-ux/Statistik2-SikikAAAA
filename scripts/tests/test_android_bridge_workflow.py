import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class AndroidBridgeWorkflowContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.android = (ROOT / ".github/workflows/ci-android.yml").read_text(encoding="utf-8")
        cls.rust = (ROOT / ".github/workflows/ci-rust.yml").read_text(encoding="utf-8")

    def test_native_readiness_is_independent_of_gradle_wrapper(self):
        self.assertIn('echo "available=true" >> "$GITHUB_OUTPUT"', self.android)
        self.assertIn('echo "bridge=true" >> "$GITHUB_OUTPUT"', self.android)
        self.assertIn('echo "native_ready=true" >> "$GITHUB_OUTPUT"', self.android)
        self.assertIn("if: steps.detect.outputs.native_ready == 'true'", self.android)
        self.assertIn("if: steps.detect.outputs.available == 'true'", self.android)
        self.assertIn("if: steps.detect.outputs.native_ready == 'true' && steps.detect.outputs.available != 'true'", self.android)

    def test_gradle_tasks_remain_wrapper_gated(self):
        self.assertIn("- name: Verify Gradle wrapper", self.android)
        self.assertIn("- name: Unit tests, lint, and debug APK (pull request)", self.android)
        self.assertIn("- name: Unit tests and lint (main)", self.android)
        self.assertGreaterEqual(
            self.android.count("if: steps.detect.outputs.available == 'true'"),
            5,
        )

    def test_main_apk_requires_native_bridge_and_committed_lockfile(self):
        self.assertIn("- name: Require native bridge for main APK release", self.android)
        self.assertIn('steps.detect.outputs.bridge', self.android)
        self.assertIn('steps.detect.outputs.native_ready', self.android)
        self.assertIn("Committed rust-core/Cargo.lock is required", self.android)

    def test_native_artifact_is_short_lived(self):
        self.assertIn("- name: Upload native bridge and generated bindings", self.android)
        self.assertIn("retention-days: 7", self.android)

    def test_android_workflow_ignores_non_android_qa_scripts(self):
        self.assertNotIn('      - "scripts/tests/**"', self.android)
        self.assertIn('      - "scripts/tests/test_check_gradle_licenses.py"', self.android)
        self.assertIn('      - "scripts/verify_elf_alignment.sh"', self.android)

    def test_rust_workflow_supports_manual_branch_runs(self):
        self.assertIn("workflow_dispatch:", self.rust)


if __name__ == "__main__":
    unittest.main()
