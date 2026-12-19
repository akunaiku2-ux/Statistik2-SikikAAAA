import importlib.util
import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "platform_ownership_guard", ROOT / "scripts/check_ownership.py"
)
guard = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(guard)


class OwnershipGuardTests(unittest.TestCase):
    def test_agent_resolution_supports_prefixes_and_session_mapping(self):
        self.assertEqual(guard.agent_for_branch("agent-core/topic"), "agent-core")
        self.assertEqual(guard.agent_for_branch("agent-app/topic"), "agent-app")
        self.assertEqual(guard.agent_for_branch("feature/topic"), "")
        session = {"arena/assigned": "agent-platform"}
        self.assertEqual(guard.agent_for_branch("arena/assigned", session), "agent-platform")
        self.assertEqual(guard.agent_for_branch("arena/other", session), "")

    def test_pr_title_must_be_conventional_for_agent_branches(self):
        self.assertEqual(guard.pr_title_violation("fix(platform): enforce ownership"), "")
        self.assertEqual(guard.pr_title_violation("docs(core/ols): update contract"), "")
        self.assertIn("Conventional Commit", guard.pr_title_violation("APP: update UI"))
        self.assertIn("required", guard.pr_title_violation(""))

    def test_path_policy_allows_v2_paths_and_rejects_peer_paths(self):
        patterns = [
            ".github/**",
            "docs/agents/platform/**",
            "docs/progress/platform/**",
            "scripts/**",
        ]
        changed = [
            "docs/agents/platform/MASTER_PROMPT.md",
            "docs/progress/platform/LEDGER.md",
            "scripts/check_ownership.py",
            "rust-core/Cargo.toml",
        ]
        self.assertEqual(
            guard.path_violations(changed, patterns),
            ["rust-core/Cargo.toml"],
        )

    def test_core_v2_paths_are_allowed_without_opening_peer_or_legacy_paths(self):
        policy = (ROOT / ".github/ownership.yml").read_text(encoding="utf-8")
        match = re.search(
            r"^  agent-core:\n((?:    - .*\n)+)", policy, re.MULTILINE
        )
        self.assertIsNotNone(match, "agent-core ownership policy is missing")
        patterns = [
            line.strip().removeprefix("- ").strip('"')
            for line in match.group(1).splitlines()
        ]
        changed = [
            "rust-core/Cargo.toml",
            "docs/agents/core/MASTER_PROMPT.md",
            "docs/progress/core/LEDGER.md",
            "docs/agent-core/MASTER-PROMPT.md",
            "docs/agents/app/MASTER_PROMPT.md",
            "docs/progress/platform/LEDGER.md",
        ]
        self.assertEqual(
            guard.path_violations(changed, patterns),
            [
                "docs/agent-core/MASTER-PROMPT.md",
                "docs/agents/app/MASTER_PROMPT.md",
                "docs/progress/platform/LEDGER.md",
            ],
        )

    def test_matching_trailer_allows_unlabelled_legacy_commit(self):
        old = "a" * 40
        new = "b" * 40
        messages = {old: "legacy subject\n", new: "agent subject\n\nAgent: platform\n"}
        log = f"{old}\takunaiku2-ux\n{new}\tStatForge PLATFORM Agent\n"

        def runner(command, text=True, input=None):
            if command[1] == "log":
                return log
            if command[1] == "show":
                return messages[command[-1]]
            if command[1] == "interpret-trailers":
                return "\n".join(
                    line for line in input.splitlines() if line.startswith("Agent:")
                )
            raise AssertionError(command)

        self.assertEqual(
            guard.trailer_violations("base", "head", "agent-platform", runner),
            [],
        )

    def test_missing_agent_trailer_fails_for_agent_identity(self):
        sha = "c" * 40
        messages = {sha: "agent subject without trailer\n"}
        log = f"{sha}\tStatForge PLATFORM Agent\n"

        def runner(command, text=True, input=None):
            if command[1] == "log":
                return log
            if command[1] == "show":
                return messages[command[-1]]
            if command[1] == "interpret-trailers":
                return ""
            raise AssertionError(command)

        violations = guard.trailer_violations("base", "head", "agent-platform", runner)
        self.assertTrue(any("missing Agent: platform" in item for item in violations))

    def test_wrong_agent_trailer_fails(self):
        sha = "d" * 40
        messages = {sha: "agent subject\n\nAgent: core\n"}
        log = f"{sha}\takunaiku2-ux\n"

        def runner(command, text=True, input=None):
            if command[1] == "log":
                return log
            if command[1] == "show":
                return messages[command[-1]]
            if command[1] == "interpret-trailers":
                return "Agent: core\n"
            raise AssertionError(command)

        violations = guard.trailer_violations("base", "head", "agent-platform", runner)
        self.assertTrue(any("does not match agent-platform" in item for item in violations))


if __name__ == "__main__":
    unittest.main()
