import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class ToolchainWorkflowContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rust = (ROOT / ".github/workflows/ci-rust.yml").read_text(encoding="utf-8")
        cls.oracle = (ROOT / ".github/workflows/ci-oracle.yml").read_text(encoding="utf-8")
        cls.android = (ROOT / ".github/workflows/ci-android.yml").read_text(encoding="utf-8")
        cls.status = (ROOT / ".github/workflows/status-monitor.yml").read_text(encoding="utf-8")

    def test_rust_workflow_change_installs_and_reports_toolchain(self):
        self.assertIn("workflow_changed=false", self.rust)
        self.assertIn(
            ".github/workflows/ci-rust.yml) workflow_changed=true", self.rust
        )
        self.assertIn('echo "workflow=$workflow_changed"', self.rust)
        self.assertIn("Report Rust toolchain versions", self.rust)
        self.assertIn("steps.changes.outputs.workflow == 'true'", self.rust)
        for command in (
            "rustc --version",
            "cargo --version",
            "rustfmt --version",
            "cargo clippy --version",
        ):
            self.assertIn(command, self.rust)

    def test_rust_workflow_only_change_does_not_force_core_quality_gates(self):
        for step in (
            "Check formatting (rust-core)",
            "Clippy (rust-core)",
            "Unit tests (rust-core)",
        ):
            self.assertIn(
                f"- name: {step}\n        if: steps.changes.outputs.rust == 'true'",
                self.rust,
            )
        self.assertIn(
            "steps.changes.outputs.workflow != 'true'", self.rust
        )

    def test_oracle_reports_r_and_jsonlite_versions_before_generation(self):
        self.assertIn("Report R toolchain versions", self.oracle)
        self.assertIn("R.version.string", self.oracle)
        self.assertIn('utils::packageVersion("jsonlite")', self.oracle)
        self.assertLess(
            self.oracle.index("Report R toolchain versions"),
            self.oracle.index("Generate NIST and base-R fixtures"),
        )

    def test_native_reports_installed_ndk_rust_target_and_bridge_tools(self):
        self.assertIn("Report native toolchain versions", self.android)
        self.assertIn('"$ANDROID_NDK_HOME/source.properties"', self.android)
        self.assertIn("Pkg.Revision=30.0.16248370", self.android)
        self.assertIn(
            'rustup target list --installed | grep -Fx "aarch64-linux-android"',
            self.android,
        )
        self.assertIn("cargo ndk --version", self.android)
        self.assertIn("uniffi-bindgen --version", self.android)

    def test_status_monitor_reports_github_cli_version(self):
        self.assertIn("Report GitHub CLI version", self.status)
        self.assertIn("run: gh --version", self.status)
        self.assertLess(
            self.status.index("Report GitHub CLI version"),
            self.status.index("Generate docs/STATUS.md"),
        )


if __name__ == "__main__":
    unittest.main()
