import tomllib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class AndroidBridgeConfigTests(unittest.TestCase):
    def test_uniffi_override_targets_the_contract_package(self):
        config = tomllib.loads(
            (ROOT / "android-app/engine-bridge/uniffi.toml").read_text(encoding="utf-8")
        )
        kotlin = config["crates"]["statforge"]["bindings"]["kotlin"]
        self.assertEqual(kotlin["package_name"], "id.statforge.bridge")
        self.assertEqual(kotlin["cdylib_name"], "statforge")
        self.assertTrue(kotlin["android"])
        self.assertTrue(kotlin["java_8_compatible"])

    def test_native_script_passes_config_and_audits_generated_packages(self):
        script = (ROOT / "scripts/build_android_engine.sh").read_text(encoding="utf-8")
        self.assertIn('--config "$BINDGEN_CONFIG"', script)
        self.assertIn('"$BINDINGS_OUT/id/statforge/bridge"', script)
        self.assertIn('"package id.statforge.bridge"', script)
        self.assertIn("Unexpected generated Kotlin package", script)
        # UniFFI 0.33.0 treats --library as a deprecated boolean; the .so is
        # the positional source and is auto-detected as library mode.
        self.assertNotIn('--library "$LIB"', script)
        self.assertIn('--no-format "$LIB"', script)


if __name__ == "__main__":
    unittest.main()
