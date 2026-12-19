import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock


ROOT = Path(__file__).resolve().parents[2]


class DevWorkflowContractTests(unittest.TestCase):
    def test_dev_workflows_have_dispatch_only_inputs_and_fail_closed_summaries(self):
        for name in ("rust", "oracle", "android"):
            workflow = (ROOT / f".github/workflows/dev-{name}.yml").read_text(
                encoding="utf-8"
            )
            self.assertIn("workflow_dispatch:", workflow)
            self.assertNotIn("pull_request:", workflow)
            self.assertNotIn("push:", workflow)
            self.assertIn("Preflight", workflow)
            self.assertIn("FAILED/BLOCKED", workflow)
            self.assertIn("- Status: PASS", workflow)

    def test_dev_rust_forwards_real_test_options(self):
        script = (ROOT / "scripts/dev_rust.sh").read_text(encoding="utf-8")
        for value in ("PACKAGE", "TEST_FILTER", "FEATURES"):
            self.assertIn(f"{value}:", script)
        self.assertIn('args+=(--package "$package")', script)
        self.assertIn('args+=(--features "$features")', script)
        self.assertIn('cargo test "${args[@]}"', script)
        self.assertIn("rust-core/Cargo.lock is absent", script)

    def test_dev_oracle_filter_is_explicit_and_empty_match_fails(self):
        generator = (ROOT / "tools/oracle_r/generate_fixtures.R").read_text(
            encoding="utf-8"
        )
        for value in ("DEV_METHOD_ID", "DEV_FAMILY", "DEV_PROFILE"):
            self.assertIn(value, generator)
        self.assertIn("ORACLE_FIXTURE_OUT", generator)
        self.assertIn("matches_dev_filter", generator)
        self.assertIn("No oracle fixtures matched", generator)
        self.assertIn('if (matches_dev_filter("general.reg.ols", "neutral"))', generator)
        workflow = (ROOT / ".github/workflows/dev-oracle.yml").read_text(encoding="utf-8")
        job_env = workflow.split("    env:\n", 1)[1].split("    steps:", 1)[0]
        self.assertNotIn("runner.", job_env)
        validator = (ROOT / "scripts/check_contract_schema.py").read_text(
            encoding="utf-8"
        )
        self.assertIn("--fixtures-dir", validator)
        self.assertIn("no oracle fixtures found under explicit directory", validator)

    def test_dev_android_supports_debug_and_release_without_fake_success(self):
        script = (ROOT / "scripts/dev_android.sh").read_text(encoding="utf-8")
        self.assertIn("debug)", script)
        self.assertIn("release)", script)
        self.assertIn('"$test_task"', script)
        self.assertIn('"$lint_task" "$assemble_task"', script)
        self.assertIn("executable android-app/gradlew is required", script)
        self.assertIn("no Gradle task was run", script)

    def test_missing_workspaces_fail_before_toolchains_run(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            for script_name in (
                "dev_rust.sh",
                "dev_oracle.sh",
                "dev_android.sh",
                "verify_android_pr.sh",
            ):
                script = ROOT / "scripts" / script_name
                result = subprocess.run(
                    ["bash", str(script)],
                    cwd=cwd,
                    env={**os.environ, "RUNNER_TEMP": str(cwd)},
                    text=True,
                    capture_output=True,
                    check=False,
                )
                self.assertNotEqual(result.returncode, 0, script_name)
                self.assertNotIn("cargo test", result.stdout)
                self.assertNotIn("Rscript", result.stdout)
                self.assertNotIn("./gradlew", result.stdout)

    def test_preflight_checks_prerequisites_without_running_toolchains(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            (cwd / "rust-core").mkdir()
            (cwd / "rust-core/Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/dev_rust.sh"), "--preflight"],
                cwd=cwd,
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn("cargo test", result.stdout)

            (cwd / "contracts/v1").mkdir(parents=True)
            (cwd / "contracts/v1/method-registry.json").write_text(
                json.dumps({"methods": ["general.ttest.one_sample"]}), encoding="utf-8"
            )
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/dev_oracle.sh"), "--preflight"],
                cwd=cwd,
                env={**os.environ, "DEV_METHOD_ID": "general.ttest.one_sample"},
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn("Rscript", result.stdout)

            (cwd / "android-app").mkdir()
            wrapper = cwd / "android-app/gradlew"
            wrapper.write_text("#!/usr/bin/env bash\nexit 99\n", encoding="utf-8")
            wrapper.chmod(0o755)
            (cwd / "android-app/settings.gradle.kts").write_text("", encoding="utf-8")
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/dev_android.sh"), "--preflight"],
                cwd=cwd,
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn("Gradle", result.stdout)

    def test_external_fixture_directory_does_not_raise_relative_path_error(self):
        # Guard has no jsonschema dependency; stub schema checks while exercising
        # the real validator's external-path branch.
        class StubValidator:
            def __init__(self, schema):
                pass

            @staticmethod
            def check_schema(schema):
                pass

            def validate(self, instance):
                pass

            def iter_errors(self, instance):
                return [object()]

        stub_jsonschema = types.ModuleType("jsonschema")
        stub_jsonschema.Draft202012Validator = StubValidator
        spec = importlib.util.spec_from_file_location(
            "check_contract_schema_external_fixtures",
            ROOT / "scripts/check_contract_schema.py",
        )
        module = importlib.util.module_from_spec(spec)
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "fixture.json").write_text("{}", encoding="utf-8")
            with (
                mock.patch.dict(sys.modules, {"jsonschema": stub_jsonschema}),
                mock.patch.object(
                    sys,
                    "argv",
                    ["check_contract_schema.py", "--fixtures-dir", directory],
                ),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                spec.loader.exec_module(module)
                self.assertEqual(module.main(), 0)

    def test_entry_points_are_executable(self):
        for name in (
            "dev_rust.sh",
            "dev_oracle.sh",
            "dev_android.sh",
            "verify_android_pr.sh",
        ):
            self.assertTrue(os.access(ROOT / "scripts" / name, os.X_OK), name)


if __name__ == "__main__":
    unittest.main()
