#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 || ! -f "$1" ]]; then
  echo "Usage: $0 <apk>" >&2
  exit 2
fi
apk=$1
command -v unzip >/dev/null || { echo "unzip is required" >&2; exit 2; }
command -v readelf >/dev/null || { echo "readelf is required" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if ! unzip -q "$apk" 'lib/*/*.so' -d "$tmp" 2>/dev/null; then
  echo "No native .so libraries found in APK (or the archive could not be read): $apk" >&2
  exit 1
fi
mapfile -t libs < <(find "$tmp" -type f -name '*.so' -print | sort)
if [[ ${#libs[@]} -eq 0 ]]; then
  echo "No native .so libraries found in APK: $apk" >&2
  exit 1
fi

failed=0
for lib in "${libs[@]}"; do
  echo "Checking ${lib#"$tmp"/}"
  headers=$(readelf -lW "$lib")
  loads=$(awk '$1 == "LOAD" { print $NF }' <<<"$headers")
  if [[ -z "$loads" ]]; then
    echo "ERROR: no PT_LOAD segments found in $lib" >&2
    failed=1
    continue
  fi
  while IFS= read -r align; do
    value=${align#0x}
    if [[ ! "$value" =~ ^[0-9a-fA-F]+$ ]] || (( 16#$value < 16384 )); then
      echo "ERROR: PT_LOAD alignment $align is below 0x4000 in $lib" >&2
      failed=1
    fi
  done <<<"$loads"
done
if (( failed != 0 )); then
  exit 1
fi
echo "All native libraries have PT_LOAD alignment >= 0x4000 (16 KB)."
