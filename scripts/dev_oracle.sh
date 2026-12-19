#!/usr/bin/env bash
set -euo pipefail

mode="${1:-run}"
if [[ "$mode" != "run" && "$mode" != "--preflight" ]]; then
  echo "dev-oracle: usage: dev_oracle.sh [--preflight]" >&2
  exit 2
fi

: "${RUNNER_TEMP:=${TMPDIR:-/tmp}}"
export DEV_METHOD_ID="${DEV_METHOD_ID:-}"
export DEV_FAMILY="${DEV_FAMILY:-}"
export DEV_PROFILE="${DEV_PROFILE:-}"
export ORACLE_FIXTURE_OUT="${ORACLE_FIXTURE_OUT:-$RUNNER_TEMP/oracle-fixtures}"

python - <<'PY'
import json
import os
from pathlib import Path

method_id = os.environ.get("DEV_METHOD_ID", "")
family = os.environ.get("DEV_FAMILY", "")
profile = os.environ.get("DEV_PROFILE", "")
if method_id and family:
    raise SystemExit("dev-oracle: use method_id or family, not both")
registry = json.loads(Path("contracts/v1/method-registry.json").read_text(encoding="utf-8"))
method_ids = set(registry["methods"])
if method_id and method_id not in method_ids:
    raise SystemExit(f"dev-oracle: unknown method_id {method_id!r}")
if family and not any(item.startswith(family + ".") for item in method_ids):
    raise SystemExit(f"dev-oracle: unknown method family {family!r}")
allowed_profiles = {"neutral", "spss", "stata", "eviews", "smartpls"}
if profile and profile not in allowed_profiles:
    raise SystemExit(f"dev-oracle: unsupported profile {profile!r}")
print(
    "dev-oracle filter: "
    f"method_id={method_id or '<all>'}, family={family or '<all>'}, profile={profile or '<all>'}"
)
PY

if [[ "$mode" == "--preflight" ]]; then
  echo "dev-oracle: filter preflight passed"
  exit 0
fi

mkdir -p "$ORACLE_FIXTURE_OUT"
Rscript tools/oracle_r/generate_fixtures.R
