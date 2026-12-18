import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
OLD_JAVA = "cf277c60eb25467037889841efdb72551f06f6c3"
OLD_ANDROID = "9fc6c4e9069bf8d3d10b2204b1fb8f6ef7065407"
NEW_JAVA = "d1374f8ac74474200d16ef8ecee22c7ae7a51880"
NEW_ANDROID = "be39fa834029ff78f1a44aa3bb0819b8fc2bd8fd"


class AndroidSdkSetupContractTests(unittest.TestCase):
    def test_ci_and_release_use_supported_pinned_actions(self):
        for relative in (".github/workflows/ci-android.yml", ".github/workflows/release.yml"):
            workflow = (ROOT / relative).read_text(encoding="utf-8")
            with self.subTest(workflow=relative):
                self.assertIn(NEW_JAVA, workflow)
                self.assertIn(NEW_ANDROID, workflow)
                self.assertNotIn(OLD_JAVA, workflow)
                self.assertNotIn(OLD_ANDROID, workflow)
                self.assertIn("packages: 'platform-tools'", workflow)
                self.assertNotIn("tools platform-tools", workflow)

    def test_sdk_setup_has_non_masking_diagnostics(self):
        for relative in (".github/workflows/ci-android.yml", ".github/workflows/release.yml"):
            workflow = (ROOT / relative).read_text(encoding="utf-8")
            with self.subTest(workflow=relative):
                self.assertIn("Report Android SDK setup diagnostics", workflow)
                self.assertIn("if: always()", workflow)
                self.assertIn("sdkmanager --version || true", workflow)
                self.assertIn("java -version || true", workflow)
                self.assertIn("ANDROID_SDK_ROOT", workflow)


if __name__ == "__main__":
    unittest.main()
