import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class AndroidBridgeWorkflowContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.android = (ROOT / ".github/workflows/ci-android.yml").read_text(encoding="utf-8")
        cls.release = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
        cls.rust = (ROOT / ".github/workflows/ci-rust.yml").read_text(encoding="utf-8")
        cls.sdk = (ROOT / ".github/workflows/ci-android-sdk.yml").read_text(encoding="utf-8")

    def test_android_sdk_setup_avoids_removed_tools_package_and_uses_node24_actions(self):
        self.assertIn("actions/setup-java@d1374f8ac74474200d16ef8ecee22c7ae7a51880 # v6.3.0", self.android)
        self.assertIn("problem-matcher: true", self.android)
        self.assertIn("android-actions/setup-android@be39fa834029ff78f1a44aa3bb0819b8fc2bd8fd # v4.0.4", self.android)
        self.assertIn("packages: platform-tools platforms;android-37.1", self.android)
        self.assertNotIn("android-actions/setup-android@9fc6c4e9069bf8d3d10b2204b1fb8f6ef7065407", self.android)

    def test_sdk_setup_diagnostics_do_not_mask_failures(self):
        for name, workflow in (("ci-android", self.android), ("release", self.release)):
            with self.subTest(workflow=name):
                self.assertIn("Report Android SDK setup diagnostics", workflow)
                self.assertIn("if: always()", workflow)
                self.assertIn("sdkmanager --version || true", workflow)
                self.assertIn("java -version || true", workflow)
                self.assertIn("ANDROID_SDK_ROOT", workflow)
                self.assertIn("packages: platform-tools platforms;android-37.1", workflow)

    def test_sdk_only_workflow_verifies_minor_api_platform_without_building_app(self):
        self.assertIn("workflow_dispatch:", self.sdk)
        self.assertIn('      - ".github/workflows/ci-android-sdk.yml"', self.sdk)
        self.assertIn("packages: platform-tools platforms;android-37.1", self.sdk)
        self.assertIn("sdkmanager --list_installed", self.sdk)
        self.assertIn('platform_dir="$sdk_root/platforms/android-37.1"', self.sdk)
        self.assertIn('test -f "$platform_dir/android.jar"', self.sdk)
        self.assertIn("Gradle/APK build: not run by this workflow", self.sdk)
        self.assertNotIn("./gradlew", self.sdk)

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
