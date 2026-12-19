import importlib.util
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "android_ci_diagnostics", ROOT / "scripts/android_ci_diagnostics.py"
)
DIAGNOSTICS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(DIAGNOSTICS)


class AndroidCiDiagnosticsTests(unittest.TestCase):
    def test_excerpt_is_bounded_and_redacts_credentials_and_formatting(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "gradle.log"
            token = "ghp_" + "A" * 36
            log.write_text(
                ("line\n" * 100)
                + "\x1b[31mFAIL\x1b[0m\n```text\n"
                f"token={token}\npassword='a-very-long-password'\n",
                encoding="utf-8",
            )
            excerpt = DIAGNOSTICS.clean_excerpt(log)
            self.assertNotIn("\x1b", excerpt)
            self.assertNotIn(token, excerpt)
            self.assertNotIn("```", excerpt)
            self.assertIn("<redacted>", excerpt)
            self.assertLessEqual(len(excerpt), DIAGNOSTICS.MAX_CHARS)
            self.assertLessEqual(len(excerpt.splitlines()), DIAGNOSTICS.MAX_LINES)

    def test_truncated_long_lines_stay_within_line_and_character_bounds(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "gradle.log"
            log.write_text("\n".join(["x" * 1000] * 100), encoding="utf-8")
            excerpt = DIAGNOSTICS.clean_excerpt(log)
            self.assertLessEqual(len(excerpt), DIAGNOSTICS.MAX_CHARS)
            self.assertLessEqual(len(excerpt.splitlines()), DIAGNOSTICS.MAX_LINES)
            self.assertIn("[truncated]", excerpt)

    def test_long_gradle_excerpt_preserves_root_cause_and_final_status(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "gradle.log"
            lines = [
                "> Task :app:generateThirdPartyLicenses FAILED",
                "FAILURE: Build failed with an exception.",
                "* What went wrong:",
                "Execution failed for task ':app:generateThirdPartyLicenses'.",
                "Caused by: java.lang.IllegalStateException: ROOT_CAUSE_FOR_APP",
            ]
            lines.extend(f"\tat example.StackFrame.line({number})" for number in range(200))
            lines.append("BUILD FAILED in 1s")
            log.write_text("\n".join(lines), encoding="utf-8")
            excerpt = DIAGNOSTICS.clean_excerpt(log)
            self.assertIn("ROOT_CAUSE_FOR_APP", excerpt)
            self.assertIn("What went wrong", excerpt)
            self.assertIn("BUILD FAILED in 1s", excerpt)
            self.assertLessEqual(len(excerpt), DIAGNOSTICS.MAX_CHARS)
            self.assertLessEqual(len(excerpt.splitlines()), DIAGNOSTICS.MAX_LINES)

    def test_excerpt_redacts_unquoted_ci_credentials(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "gradle.log"
            github_value = "not-a-real-github-value"
            password_value = "not-a-real-password"
            log.write_text(
                f"GITHUB_TOKEN={github_value}\npassword={password_value}\n",
                encoding="utf-8",
            )
            excerpt = DIAGNOSTICS.clean_excerpt(log)
            self.assertNotIn(github_value, excerpt)
            self.assertNotIn(password_value, excerpt)
            self.assertIn("<redacted>", excerpt)

    def test_summary_and_issue_body_include_bounded_excerpt(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "android.log"
            summary = Path(directory) / "summary.md"
            log.write_text("test failed\nlint passed\n", encoding="utf-8")
            DIAGNOSTICS.write_summary(
                summary,
                "Android PR verification",
                ["Status: FAILED/BLOCKED"],
                [log],
            )
            rendered = summary.read_text(encoding="utf-8")
            self.assertIn("Android PR verification", rendered)
            self.assertIn("Status: FAILED/BLOCKED", rendered)
            self.assertIn("test failed", rendered)
            body = DIAGNOSTICS.build_issue_body("https://example.test/run/1", log)
            self.assertIn("https://example.test/run/1", body)
            self.assertIn("lint passed", body)

    def test_issue_publication_uses_github_api_without_response_logging(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "android.log"
            log.write_text("failure detail", encoding="utf-8")
            captured = {}

            def fake_run(args, **kwargs):
                payload_path = Path(args[args.index("--input") + 1])
                captured["payload"] = json.loads(payload_path.read_text(encoding="utf-8"))
                captured["payload_path"] = payload_path
                captured["payload_exists_during_call"] = payload_path.exists()
                return SimpleNamespace(returncode=0)

            with mock.patch.object(DIAGNOSTICS.subprocess, "run", side_effect=fake_run):
                DIAGNOSTICS.publish_issue_comment(
                    "owner/repository", 77, "https://example.test/run/2", log
                )
            self.assertTrue(captured["payload_exists_during_call"])
            self.assertIn("failure detail", captured["payload"]["body"])
            self.assertFalse(captured["payload_path"].exists())

    def test_independent_gradle_runner_continues_after_test_failure(self):
        # This is a test double only; it is not evidence of an Android build.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "source"
            app = root / "android-app"
            app.mkdir(parents=True)
            (app / "settings.gradle.kts").write_text("", encoding="utf-8")
            calls = Path(directory) / "gradle-calls.txt"
            wrapper = app / "gradlew"
            wrapper.write_text(
                "#!/usr/bin/env bash\n"
                "printf '%s\\n' \"$*\" >> \"$GRADLE_CALLS\"\n"
                "if [[ \"$*\" == *testDebugUnitTest* ]]; then exit 7; fi\n"
                "exit 0\n",
                encoding="utf-8",
            )
            wrapper.chmod(0o755)
            runner_temp = Path(directory) / "runner-temp"
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/verify_android_pr.sh")],
                cwd=root,
                env={
                    **os.environ,
                    "ANDROID_PROJECT_ROOT": str(root),
                    "RUNNER_TEMP": str(runner_temp),
                    "GRADLE_CALLS": str(calls),
                    "VARIANT": "debug",
                    "TEST_FILTER": "",
                },
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0, result.stderr)
            status = (runner_temp / "android-pr-status.env").read_text(encoding="utf-8")
            self.assertIn("test=7", status)
            self.assertIn("lint=0", status)
            self.assertIn("assemble=0", status)
            for name in ("test", "lint", "assemble"):
                self.assertTrue((runner_temp / f"android-pr-{name}.log").is_file(), name)
            self.assertIn(":app:lintDebug", calls.read_text(encoding="utf-8"))
            self.assertIn(":app:assembleDebug", calls.read_text(encoding="utf-8"))

    def test_runner_fails_closed_when_wrapper_version_fails(self):
        # This is a test double only; it is not evidence of an Android build.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "source"
            app = root / "android-app"
            app.mkdir(parents=True)
            (app / "settings.gradle.kts").write_text("", encoding="utf-8")
            calls = Path(directory) / "gradle-calls.txt"
            wrapper = app / "gradlew"
            wrapper.write_text(
                "#!/usr/bin/env bash\n"
                "printf '%s\\n' \"$*\" >> \"$GRADLE_CALLS\"\n"
                "if [[ \"$1\" == \"--version\" ]]; then exit 9; fi\n"
                "exit 0\n",
                encoding="utf-8",
            )
            wrapper.chmod(0o755)
            runner_temp = Path(directory) / "runner-temp"
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/verify_android_pr.sh")],
                cwd=root,
                env={
                    **os.environ,
                    "ANDROID_PROJECT_ROOT": str(root),
                    "RUNNER_TEMP": str(runner_temp),
                    "GRADLE_CALLS": str(calls),
                },
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0, result.stderr)
            status = (runner_temp / "android-pr-status.env").read_text(encoding="utf-8")
            self.assertIn("version=9", status)
            self.assertNotIn("test=", status)
            self.assertNotIn("testDebugUnitTest", calls.read_text(encoding="utf-8"))
            self.assertTrue((runner_temp / "android-pr-combined.log").is_file())

    def test_runner_fails_closed_when_log_tee_fails(self):
        # This is a test double only; it is not evidence of an Android build.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "source"
            app = root / "android-app"
            app.mkdir(parents=True)
            (app / "settings.gradle.kts").write_text("", encoding="utf-8")
            wrapper = app / "gradlew"
            wrapper.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            wrapper.chmod(0o755)
            bin_dir = Path(directory) / "bin"
            bin_dir.mkdir()
            tee = bin_dir / "tee"
            tee.write_text("#!/usr/bin/env bash\nexit 1\n", encoding="utf-8")
            tee.chmod(0o755)
            runner_temp = Path(directory) / "runner-temp"
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/verify_android_pr.sh")],
                cwd=root,
                env={
                    **os.environ,
                    "PATH": f"{bin_dir}:{os.environ['PATH']}",
                    "ANDROID_PROJECT_ROOT": str(root),
                    "RUNNER_TEMP": str(runner_temp),
                },
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0, result.stderr)
            status = (runner_temp / "android-pr-status.env").read_text(encoding="utf-8")
            test_status = next(line for line in status.splitlines() if line.startswith("test="))
            self.assertNotEqual(test_status, "test=0")


if __name__ == "__main__":
    unittest.main()
