#!/usr/bin/env python3
"""Check objective A.12 repository hygiene without editing any files.

The CI invocation supplies a changed-file list so legacy findings on peer-owned
paths are not silently rewritten by PLATFORM.  Omitting that list scans the
whole worktree for a manual audit.  Artifact paths are always checked across
the worktree, including untracked files.
"""
from __future__ import annotations

import argparse
import os
import re
from pathlib import Path


# Keep the marker words split in this source file: the scanner must not report
# its own regular expression as an actionable marker.
MARKER_RE = re.compile(r"\b(?:" + "TO" + r"DO|FIX" + r"ME)\b")
INLINE_CODE_RE = re.compile(r"`+[^`]*`+")
ISSUE_RE = re.compile(
    r"(?i)(?:\bissue\s*#?\s*\d+\b|(?<![\w])#\d+\b|/issues/\d+\b)"
)
GENERATED_DIRS = {
    ".git",
    ".gradle",
    ".idea",
    ".venv",
    "__pycache__",
    "node_modules",
    "target",
    "build",
}
PROHIBITED_DIRS = {"temp", "misc", "old"}
MARKDOWN_SUFFIXES = {".md", ".markdown", ".mdx"}


class Finding:
    """Small dependency-free finding object (also easy to import in tests)."""

    def __init__(self, kind: str, path: str, line: int | None, detail: str):
        self.kind = kind
        self.path = path
        self.line = line
        self.detail = detail

    def render(self) -> str:
        location = self.path if self.line is None else f"{self.path}:{self.line}"
        return f"A.12 {self.kind}: {location}: {self.detail}"


def is_emoji(char: str) -> bool:
    """Return whether a code point is in an emoji/symbol block.

    Box drawing and arrows are deliberately excluded: they are used in the
    repository's text diagrams and are not emoji.  The keycap combining mark is
    included so a keycap sequence cannot evade the check.
    """
    codepoint = ord(char)
    return (
        0x1F000 <= codepoint <= 0x1FAFF
        or 0x2600 <= codepoint <= 0x27BF
        or 0x2B00 <= codepoint <= 0x2BFF
        or codepoint in {0x23F2, 0x23F3, 0x23F8, 0x23F9, 0x23FA, 0x20E3}
    )


def emoji_in_text(text: str) -> list[tuple[int, int]]:
    return [
        (index, ord(char))
        for index, char in enumerate(text)
        if is_emoji(char)
    ]


def has_issue_reference(line: str) -> bool:
    return bool(ISSUE_RE.search(line))


def is_tracking_status_line(path: str, line: str) -> bool:
    """Recognize ledger rows and prose describing queue status.

    A status value in a LEDGER is not a request to leave source work
    unfinished.  Inline-code references are removed before this function is
    called, so ordinary documentation references do not need a special case.
    """
    normalized = path.replace("\\", "/")
    if normalized.endswith("/LEDGER.md") or normalized == "LEDGER.md":
        if line.lstrip().startswith("|"):
            return True
    if normalized.startswith("docs/progress/") and re.search(
        r"(?i)\b(?:status|ledger|remain|remains|tetap)\b", line
    ):
        return True
    return False


def scan_text(path: str, text: str, *, commit: bool = False) -> list[Finding]:
    findings: list[Finding] = []
    for line_number, line in enumerate(text.splitlines(), 1):
        for _index, codepoint in emoji_in_text(line):
            findings.append(
                Finding(
                    "emoji",
                    path,
                    line_number,
                    f"U+{codepoint:04X} is prohibited in documents, commits, or code",
                )
            )

        # Backtick references in Markdown describe syntax; they are not source
        # comments.  Commit messages are scanned without this Markdown exemption.
        is_markdown = Path(path).suffix.lower() in MARKDOWN_SUFFIXES
        candidate = line if commit or not is_markdown else INLINE_CODE_RE.sub("", line)
        if not MARKER_RE.search(candidate) or has_issue_reference(candidate):
            continue
        if not commit and is_tracking_status_line(path, candidate):
            continue
        findings.append(
            Finding(
                "unlinked task marker",
                path,
                line_number,
                "add an Issue reference (#number or /issues/number) or remove the marker",
            )
        )
    return findings


def prohibited_artifact(path: str) -> str | None:
    normalized = path.replace("\\", "/").strip("/")
    parts = normalized.split("/")
    if any(part in PROHIBITED_DIRS for part in parts[:-1]):
        return "prohibited directory"
    if parts[-1].lower().endswith((".orig", ".bak")):
        return "backup artifact"
    return None


def read_changed_paths(paths_file: Path) -> list[str]:
    return [
        line.strip()
        for line in paths_file.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]


def worktree_files(root: Path) -> list[Path]:
    files: list[Path] = []
    for directory, dirnames, filenames in os.walk(root):
        current = Path(directory)
        dirnames[:] = sorted(
            name for name in dirnames if name not in GENERATED_DIRS
        )
        for filename in sorted(filenames):
            files.append(current / filename)
    return files


def relative_path(root: Path, path: Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def scan_commit_log(path: Path) -> list[Finding]:
    """Scan git log output containing NUL-separated SHA/message pairs."""
    raw = path.read_bytes().decode("utf-8")
    if "\0" not in raw:
        return scan_text("<commit-messages>", raw, commit=True)
    fields = raw.split("\0")
    findings: list[Finding] = []
    for index in range(0, len(fields) - 1, 2):
        sha = fields[index].strip()
        message = fields[index + 1]
        commit_path = f"commit {sha or 'unknown'}"
        findings.extend(scan_text(commit_path, message, commit=True))
    return findings


def run(
    root: Path, changed_file: Path | None, commits_file: Path | None
) -> list[Finding]:
    root = root.resolve()
    all_files = worktree_files(root)
    findings: list[Finding] = []

    for path in all_files:
        relative = relative_path(root, path)
        artifact = prohibited_artifact(relative)
        if artifact:
            findings.append(
                Finding(artifact, relative, None, "remove or relocate the artifact")
            )

    if changed_file is None:
        content_files = all_files
    else:
        content_files = []
        for raw in read_changed_paths(changed_file):
            path = root / raw
            if path.is_file():
                content_files.append(path)

    seen: set[Path] = set()
    for path in content_files:
        if path in seen:
            continue
        seen.add(path)
        try:
            text = path.read_bytes().decode("utf-8")
        except (UnicodeDecodeError, OSError):
            # Binary files are covered by the artifact and secret/size guards;
            # decoding them as text would create misleading findings.
            continue
        relative = relative_path(root, path)
        findings.extend(scan_text(relative, text))

    if commits_file is not None:
        findings.extend(scan_commit_log(commits_file))
    return findings


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--files", type=Path, help="newline-separated changed-file list")
    parser.add_argument("--commits", type=Path, help="NUL-separated git log output")
    args = parser.parse_args(argv)

    findings = run(args.root, args.files, args.commits)
    for finding in findings:
        print(finding.render())
    if findings:
        print(
            f"A.12 scan failed with {len(findings)} finding(s). "
            "Fix PLATFORM-owned paths here; open an Issue for peer-owned paths."
        )
        return 1
    print("A.12 scan OK: no prohibited artifacts, emoji, or unlinked task markers in scope.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
