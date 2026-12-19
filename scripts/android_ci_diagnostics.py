#!/usr/bin/env python3
"""Render bounded, credential-redacted Android CI diagnostics."""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path

ANSI_ESCAPE = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
REDACTION_PATTERNS = (
    re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b"),
    re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----"),
    re.compile(
        r"(?i)\b(password|passwd|secret|api[_-]?key|access[_-]?token|auth[_-]?token|github[_-]?token|gh[_-]?token|android[_-]?keystore[_-]?base64|token)\s*[:=]\s*(?:['\"][^'\"]*['\"]|[^\s]+)"
    ),
)
MAX_LINES = 80
MAX_CHARS = 12_000
FAILURE_MARKER = re.compile(
    r"(?i)(what went wrong|caused by:|execution failed|build failed|failure:|\bfail\b|error:)"
)


def _select_lines(lines: list[str]) -> list[str]:
    """Keep failure context and the final status when a log is too long."""
    if len(lines) <= MAX_LINES:
        return lines
    marker_indices = [
        index for index, line in enumerate(lines) if FAILURE_MARKER.search(line)
    ]
    if not marker_indices:
        return lines[-MAX_LINES:]
    if len(marker_indices) > 8:
        marker_indices = marker_indices[:4] + marker_indices[-4:]
    # Reserve room for headers and the final build status, then add a small
    # context window around each failure marker. Overlap only reduces the size.
    selected = set(range(min(4, len(lines))))
    selected.update(range(max(0, len(lines) - 16), len(lines)))
    for index in marker_indices:
        selected.update(range(max(0, index - 2), min(len(lines), index + 5)))
    return [lines[index] for index in sorted(selected)]


def _bound_text(text: str) -> str:
    if len(text) <= MAX_CHARS:
        return text
    # Keep the separator on the current line so truncation cannot exceed MAX_LINES.
    separator = " ... [truncated] ... "
    remaining = MAX_CHARS - len(separator)
    head_length = remaining // 2
    tail_length = remaining - head_length
    return text[:head_length] + separator + text[-tail_length:]


def clean_excerpt(path: str | Path) -> str:
    """Return a bounded log tail with ANSI, formatting, and credentials removed."""
    log_path = Path(path)
    if not log_path.is_file():
        return ""
    try:
        text = log_path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""
    text = ANSI_ESCAPE.sub("", text).replace("\r", "")
    for pattern in REDACTION_PATTERNS:
        text = pattern.sub("<redacted>", text)
    text = text.replace("```", "'''")
    return _bound_text("\n".join(_select_lines(text.splitlines())))


def write_summary(
    summary_path: str | Path,
    title: str,
    statuses: list[str],
    logs: list[str | Path],
) -> None:
    """Append a concise Markdown summary and bounded log excerpts."""
    with Path(summary_path).open("a", encoding="utf-8") as summary:
        summary.write(f"\n### {title}\n\n")
        for status in statuses:
            summary.write(f"- {status}\n")
        for raw_log in logs:
            log = Path(raw_log)
            excerpt = clean_excerpt(log)
            summary.write(f"\n#### `{log.name}`\n\n")
            if excerpt:
                summary.write(f"```text\n{excerpt}\n```\n")
            else:
                summary.write("No log was produced for this check.\n")


def build_issue_body(run_url: str, log_path: str | Path) -> str:
    excerpt = clean_excerpt(log_path) or "No log was produced for this check."
    return (
        "## Android CI diagnostics\n\n"
        f"Run: {run_url}\n\n"
        "This is a bounded, credential-redacted excerpt from the CI log. "
        "Consult the run for the complete log when artifact upload succeeds.\n\n"
        f"```text\n{excerpt}\n```\n"
    )


def publish_issue_comment(repo: str, issue: int, run_url: str, log_path: str | Path) -> None:
    """Publish a diagnostic comment without printing credentials or response bodies."""
    body = build_issue_body(run_url, log_path)
    with tempfile.NamedTemporaryFile(
        mode="w", encoding="utf-8", suffix=".json", delete=False
    ) as payload_file:
        json.dump({"body": body}, payload_file)
        payload_path = Path(payload_file.name)
    try:
        result = subprocess.run(
            [
                "gh",
                "api",
                f"repos/{repo}/issues/{issue}/comments",
                "-X",
                "POST",
                "--input",
                str(payload_path),
            ],
            check=False,
            capture_output=True,
            text=True,
        )
    finally:
        payload_path.unlink(missing_ok=True)
    if result.returncode != 0:
        raise RuntimeError(f"GitHub issue comment failed with exit code {result.returncode}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    summary = subparsers.add_parser("summary")
    summary.add_argument("--summary", required=True)
    summary.add_argument("--title", required=True)
    summary.add_argument("--status", action="append", default=[])
    summary.add_argument("--log", action="append", default=[])

    issue = subparsers.add_parser("issue")
    issue.add_argument("--repo", required=True)
    issue.add_argument("--issue", type=int, required=True)
    issue.add_argument("--run-url", required=True)
    issue.add_argument("--log", required=True)

    args = parser.parse_args()
    if args.command == "summary":
        write_summary(args.summary, args.title, args.status, args.log)
    else:
        publish_issue_comment(args.repo, args.issue, args.run_url, args.log)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
