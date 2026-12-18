#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel 2>/dev/null || pwd)
for agent in core app platform; do
  file="$root/docs/progress/$agent.md"
  echo "## $agent"
  if [[ -f "$file" ]]; then
    sed -n '1,80p' "$file"
  else
    echo "No progress log found."
  fi
  echo
done
if command -v gh >/dev/null 2>&1; then
  echo "## Open repository issues"
  gh issue list --state open --limit 100
else
  echo "GitHub CLI unavailable; issue list omitted (not inferred)."
fi
