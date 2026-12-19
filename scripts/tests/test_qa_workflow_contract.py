import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class QaWorkflowContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rust = (ROOT / ".github/workflows/ci-rust.yml").read_text(encoding="utf-8")
        cls.oracle = (ROOT / ".github/workflows/ci-oracle.yml").read_text(encoding="utf-8")
        cls.contract = (ROOT / ".github/workflows/ci-contract.yml").read_text(encoding="utf-8")
        cls.android = (ROOT / ".github/workflows/ci-android.yml").read_text(encoding="utf-8")
        cls.release = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
        cls.release_docs = (ROOT / "docs/release/README.md").read_text(encoding="utf-8")

    def test_rust_workflow_preserves_lockfile_handoff_and_manual_dispatch(self):
        self.assertIn("workflow_dispatch:", self.rust)
        self.assertIn("Resolve workspace lockfile for reproducible bridge handoff", self.rust)
        self.assertIn("find qa -type f -name", self.rust)
        self.assertNotIn("cargo fmt --manifest-path qa/Cargo.toml --all", self.rust)
        self.assertIn("Upload resolved Cargo.lock for native bridge handoff", self.rust)
        self.assertIn("retention-days: 7", self.rust)
        self.assertIn("cargo deny --manifest-path rust-core/Cargo.toml check", self.rust)

    def test_oracle_workflow_runs_r_and_uploads_per_case_report(self):
        self.assertIn("Rscript tools/oracle_r/generate_fixtures.R", self.oracle)
        self.assertIn("Classify fixtures against live catalog", self.oracle)
        self.assertIn("Resolve CORE and QA lockfiles", self.oracle)
        self.assertIn("grep -qi yanked", self.oracle)
        self.assertIn("tools/oracle_r/*", self.oracle)
        self.assertIn("Upload oracle harness report", self.oracle)
        self.assertIn('"status":"deferred"', self.oracle)
        self.assertIn('"numeric_comparison_performed":false', self.oracle)
        self.assertIn("workflow_dispatch:", self.oracle)
        self.assertIn("schedule:", self.oracle)
        self.assertIn('- "contracts/v1/**"', self.oracle)
        self.assertIn('- "scripts/check_contract_schema.py"', self.oracle)
        self.assertIn("Verify oracle fixture coverage and request consistency", self.oracle)
        self.assertIn("Upload oracle fixtures", self.oracle)
        self.assertIn("retention-days: 7", self.oracle)
        self.assertIn("No Rust-vs-R numeric comparison was performed", self.oracle)

    def test_qa_imports_follow_the_cdylib_library_target_name(self):
        for relative in ("qa/contract-tests/src/lib.rs", "qa/oracle-harness/src/lib.rs"):
            source = (ROOT / relative).read_text(encoding="utf-8")
            self.assertNotIn("stat_ffi::", source, relative)
        contract = (ROOT / "qa/contract-tests/src/lib.rs").read_text(encoding="utf-8")
        oracle = (ROOT / "qa/oracle-harness/src/lib.rs").read_text(encoding="utf-8")
        self.assertIn("statforge::engine_info()", contract)
        self.assertIn("Value::is_boolean", contract)
        self.assertNotIn("Value::is_bool)", contract)
        self.assertIn("statforge::list_methods()", contract)
        self.assertEqual(contract.count("statforge::new_session()"), 2)
        self.assertIn("statforge::list_methods()", oracle)
        self.assertEqual(oracle.count("statforge::engine_info()"), 2)
        self.assertIn('.filter(|(_, status)| status.as_str() == "planned")', oracle)
        self.assertNotIn('.filter(|(_, status)| status == "planned")', oracle)
        for manifest in (
            ROOT / "qa/contract-tests/Cargo.toml",
            ROOT / "qa/oracle-harness/Cargo.toml",
        ):
            self.assertIn(
                'statforge = { package = "stat-ffi", path = "../../rust-core/stat-ffi" }',
                manifest.read_text(encoding="utf-8"),
            )

    def test_oracle_generator_targets_expanded_fixture_coverage(self):
        generator = (ROOT / "tools/oracle_r/generate_fixtures.R").read_text(encoding="utf-8")
        additional = (ROOT / "tools/oracle_r/generate_additional_fixtures.R").read_text(
            encoding="utf-8"
        )
        self.assertIn(
            'source(file.path(root, "tools", "oracle_r", "generate_additional_fixtures.R"))',
            generator,
        )
        self.assertIn("assert len(files) >= 32", self.oracle)
        self.assertEqual(additional.count("write_fixture("), 14)
        for method_id in (
            "general.reg.logit_binary",
            "general.glm.poisson",
            "general.nonpar.friedman",
            "general.reliability.cronbach_alpha",
            "general.corr.partial",
            "general.diag.roc_auc",
            "econ.ts.arima",
            "econ.ts.lag_selection",
            "general.anova.ancova",
        ):
            self.assertIn(method_id, additional)
        self.assertIn("general.crosstabs.association", additional)
        self.assertIn("cramers_v", additional)
        self.assertIn("fisher", additional)
        registry = json.loads(
            (ROOT / "contracts/v1/method-registry.json").read_text(encoding="utf-8")
        )
        for method_id in (
            "general.reg.logit_binary",
            "general.glm.poisson",
            "general.nonpar.friedman",
            "general.reliability.cronbach_alpha",
            "general.corr.partial",
            "general.diag.roc_auc",
            "econ.ts.arima",
            "econ.ts.lag_selection",
            "general.anova.ancova",
        ):
            self.assertIn(method_id, registry["methods"])

    def test_gradle_license_report_uses_gradle9_no_parallel(self):
        command = "./gradlew --no-parallel --stacktrace :app:generateThirdPartyLicenses"
        self.assertEqual(self.android.count(command), 1)
        self.assertEqual(self.release.count(command), 1)
        self.assertNotIn("./gradlew :app:generateThirdPartyLicenses", self.android)
        self.assertNotIn("./gradlew :app:generateThirdPartyLicenses", self.release)

    def test_gradle_license_diagnostics_preserve_failure_and_upload_logs(self):
        for workflow in (self.android, self.release):
            self.assertIn("set -euo pipefail", workflow)
            self.assertIn(
                '2>&1 | tee "$RUNNER_TEMP/gradle-license-report.log"', workflow
            )
            self.assertIn(
                '2>&1 | tee -a "$RUNNER_TEMP/gradle-license-report.log"', workflow
            )
            self.assertIn("Upload Gradle license diagnostics", workflow)
            self.assertIn(
                "if: always() && steps.detect.outputs.available == 'true'", workflow
            )
            self.assertIn("${{ runner.temp }}/gradle-license-report.log", workflow)
            self.assertIn("retention-days: 7", workflow)

    def test_release_workflow_does_not_run_for_generic_qa_tests(self):
        self.assertNotIn('      - "scripts/tests/**"', self.release)
        self.assertIn('      - "scripts/tests/test_check_gradle_licenses.py"', self.release)
        self.assertEqual(self.release.count('      - "scripts/build_android_engine.sh"'), 1)
        self.assertIn('tags: ["v*"]', self.release)
        self.assertIn("cancel-in-progress: false", self.release)
        for issue_number in (2, 14, 22, 40, 68):
            self.assertIn(f"gh issue view {issue_number}", self.release)
        self.assertIn("--prerelease", self.release)
        self.assertIn("DEBUG-SIGNED", self.release)
        self.assertIn("docs/progress/core.md", self.release)
        self.assertIn("docs/progress/app.md", self.release)
        self.assertIn("docs/progress/platform.md", self.release)
        self.assertIn("--notes-file", self.release)
        self.assertIn("actions/setup-java@d1374f8ac74474200d16ef8ecee22c7ae7a51880 # v6.3.0", self.release)
        self.assertIn("android-actions/setup-android@be39fa834029ff78f1a44aa3bb0819b8fc2bd8fd # v4.0.4", self.release)
        self.assertIn("packages: platform-tools platforms;android-37.1", self.release)
        self.assertIn("--verify-tag", self.release)
        self.assertIn("sha256sum", self.release)
        self.assertIn("SHA256SUMS", self.release)
        self.assertTrue((ROOT / "docs/release/CHECKLIST.md").is_file())

    def test_release_workflow_disables_cargo_and_gradle_caches(self):
        self.assertNotIn("Swatinem/rust-cache", self.release)
        self.assertIn("- name: Set up Gradle without cache", self.release)
        self.assertIn("cache-disabled: true", self.release)
        self.assertNotIn("cache: gradle", self.release)

    def test_version_tag_release_fails_closed_without_android_project(self):
        self.assertIn("- name: Require Android project for version-tag releases", self.release)
        self.assertIn("if: github.ref_type == 'tag' && steps.detect.outputs.available != 'true'", self.release)
        self.assertIn("refusing a green no-op release", self.release)

    def test_release_signing_handoff_documents_secrets_without_credentials(self):
        for name in [
            "ANDROID_KEYSTORE_BASE64",
            "ANDROID_KEYSTORE_PASSWORD",
            "ANDROID_KEY_ALIAS",
            "ANDROID_KEY_PASSWORD",
        ]:
            self.assertIn(name, self.release_docs)
        self.assertIn("debug-signed fallback", self.release_docs)
        self.assertIn("Do not commit", self.release_docs)

    def test_contract_workflow_reacts_to_core_and_qa_changes(self):
        self.assertGreaterEqual(self.contract.count('- "rust-core/**"'), 2)
        self.assertIn("python scripts/check_contract_schema.py", self.contract)
        self.assertIn("Resolve CORE and QA lockfiles", self.contract)
        self.assertIn("grep -qi yanked", self.contract)
        self.assertIn("contracts/v1/method-registry.json", self.contract)
        self.assertIn("scripts/validate_engine_outputs.py", self.contract)
        self.assertIn("cargo test --locked --manifest-path qa/Cargo.toml -p contract-tests", self.contract)
        self.assertIn("if [[ ! -f rust-core/Cargo.lock ]]", self.contract)
        self.assertIn("if: steps.runtime.outputs.ready == 'true'", self.contract)
        self.assertIn("No live FFI output was tested", self.contract)


if __name__ == "__main__":
    unittest.main()
