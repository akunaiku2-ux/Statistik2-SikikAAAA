#!/usr/bin/env python3
"""Fail an agent-prefixed PR when paths or agent trailers escape its policy."""
from __future__ import annotations

import fnmatch
import os
import re
import subprocess
import sys
from pathlib import Path


AGENTS = {
    "agent-core": "core",
    "agent-app": "app",
    "agent-platform": "platform",
}
AGENT_AUTHORS = {
    "core": "StatForge CORE Agent",
    "app": "StatForge APP Agent",
    "platform": "StatForge PLATFORM Agent",
}
CONVENTIONAL_TITLE = re.compile(
    r"^(feat|fix|perf|refactor|test|docs|build|ci|chore|revert)"
    r"(?:\([a-z0-9]+(?:/[a-z0-9_-]+)*\))?: .+$"
)


def pr_title_violation(title):
    if not title:
        return "PR title is required for an agent branch"
    if not CONVENTIONAL_TITLE.match(title):
        return f"PR title {title!r} is not a Conventional Commit"
    return ""


def agent_for_branch(branch, session_agents=None):
    """Resolve an agent prefix or an explicit Arena session mapping."""
    session_agents = session_agents or {}
    if branch in session_agents:
        candidate = session_agents[branch]
        return candidate if candidate in AGENTS else ""
    prefix = branch.split("/", 1)[0]
    return prefix if prefix in AGENTS else ""


def path_violations(changed, patterns):
    """Return changed paths outside the allowlist or inside a denied path."""
    allowed = [pattern for pattern in patterns if not pattern.startswith("!")]
    denied = [pattern[1:] for pattern in patterns if pattern.startswith("!")]
    violations = []
    for path in changed:
        is_allowed = any(fnmatch.fnmatchcase(path, pattern) for pattern in allowed)
        is_denied = any(fnmatch.fnmatchcase(path, pattern) for pattern in denied)
        if not is_allowed or is_denied:
            violations.append(path)
    return violations


def _runner_call(runner, command, **kwargs):
    return runner(command, text=True, **kwargs)


def trailer_violations(base, head, agent, runner=None):
    """Validate agent trailers while tolerating unlabelled legacy commits.

    Squash-merged branch histories can contain older commits by the shared GitHub
    account without an Agent trailer. Commits by the current agent identity must
    have the correct trailer, any explicit trailer must match the branch role,
    and the PR must contain at least one matching trailer.
    """
    runner = runner or subprocess.check_output
    role = AGENTS[agent]
    expected_author = AGENT_AUTHORS[role]
    log = _runner_call(
        runner,
        ["git", "log", "--format=%H%x09%an", f"{base}..{head}"],
    )
    violations = []
    matching = 0
    for entry in log.splitlines():
        if not entry.strip():
            continue
        sha, author = entry.split("\t", 1)
        message = _runner_call(
            runner,
            ["git", "show", "-s", "--format=%B", sha],
        )
        parsed = _runner_call(
            runner,
            ["git", "interpret-trailers", "--parse"],
            input=message,
        )
        trailers = []
        for line in parsed.splitlines():
            match = re.match(r"^Agent:\s*(\S+)\s*$", line, re.IGNORECASE)
            if match:
                trailers.append(match.group(1))
        if trailers:
            for trailer in trailers:
                if trailer == role:
                    matching += 1
                else:
                    violations.append(
                        f"{sha[:12]}: Agent: {trailer} does not match {agent} (expected Agent: {role})"
                    )
        elif author == expected_author:
            violations.append(f"{sha[:12]}: missing Agent: {role} trailer")
    if matching == 0:
        violations.append(f"no matching Agent: {role} trailer found in the PR commit range")
    return violations


def main():
    branch = os.environ.get("HEAD_REF", "")
    base = os.environ["BASE_SHA"]
    head = os.environ["HEAD_SHA"]
    try:
        import yaml
    except ImportError as exc:
        raise SystemExit("PyYAML is required by ci-guard") from exc

    policy = yaml.safe_load(Path(".github/ownership.yml").read_text(encoding="utf-8"))
    session_agents = policy.get("session_branch_agents", {}) or {}
    agent = agent_for_branch(branch, session_agents)
    if not agent:
        print(f"Ownership check: unrestricted non-agent branch {branch!r}")
        return 0

    title_violation = pr_title_violation(os.environ.get("PR_TITLE", ""))
    patterns = policy["agents"][agent]
    changed = subprocess.check_output(
        ["git", "diff", "--name-only", f"{base}...{head}"], text=True
    ).splitlines()
    violations = path_violations(changed, patterns)
    if title_violation:
        violations.append(title_violation)
    violations.extend(trailer_violations(base, head, agent))
    if violations:
        print(f"Ownership violation for {branch}:")
        for violation in violations:
            print(f"  - {violation}")
        print(
            "Move the change to an owned-path branch or correct the Agent trailer. "
            "Open an Issue for the owning agent (for:core, for:app, or for:platform) "
            "with reproduction and expected outcome."
        )
        return 1
    print(
        f"Ownership OK: {len(changed)} changed path(s) within {agent} allowlist; "
        "agent trailer validation passed."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
