#!/usr/bin/env bash
# Run a command and, on failure, surface its output as a GitHub error
# annotation so failing CI output is readable without digging through logs.
# Usage: run_annotated.sh "<title>" -- <command> [args...]
set -uo pipefail

if [[ $# -lt 3 || "$2" != "--" ]]; then
  echo "usage: run_annotated.sh <title> -- <command> [args...]" >&2
  exit 2
fi
label=$1
shift 2

tmp=$(mktemp)
"$@" 2>&1 | tee "$tmp"
code=${PIPESTATUS[0]}

if [[ $code -ne 0 ]]; then
  msg=$(head -c 16000 "$tmp" | tr '\n' '|' | sed -e 's/%/%25/g' -e 's/\r/%0D/g')
  echo "::error title=${label}::${msg}"
fi
rm -f "$tmp"
exit "$code"
