#!/usr/bin/env bash
# Run independent Android checks for a validated PR checkout.
set -u -o pipefail

mode="${1:-run}"
if [[ "$mode" != "run" && "$mode" != "--preflight" ]]; then
  echo "verify_android_pr.sh: usage: verify_android_pr.sh [--preflight]" >&2
  exit 2
fi

project_root="${ANDROID_PROJECT_ROOT:-$PWD}"
runner_temp="${RUNNER_TEMP:-${TMPDIR:-/tmp}}"
variant="${VARIANT:-debug}"
test_filter="${TEST_FILTER:-}"
case "$variant" in
  debug)
    test_task=":app:testDebugUnitTest"
    lint_task=":app:lintDebug"
    assemble_task=":app:assembleDebug"
    ;;
  release)
    test_task=":app:testReleaseUnitTest"
    lint_task=":app:lintRelease"
    assemble_task=":app:assembleRelease"
    ;;
  *)
    echo "verify_android_pr.sh: variant must be debug or release; no Gradle task was run." >&2
    exit 2
    ;;
esac

wrapper="$project_root/android-app/gradlew"
if [[ ! -x "$wrapper" ]]; then
  echo "verify_android_pr.sh: executable android-app/gradlew is required; no Gradle task was run." >&2
  exit 1
fi
if [[ ! -f "$project_root/android-app/settings.gradle.kts" && ! -f "$project_root/android-app/settings.gradle" ]]; then
  echo "verify_android_pr.sh: Android settings file is required; no Gradle task was run." >&2
  exit 1
fi

if [[ "$mode" == "--preflight" ]]; then
  if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
    echo "ready=true" >> "$GITHUB_OUTPUT" || exit 1
  fi
  echo "verify_android_pr.sh: project preflight passed for $variant"
  exit 0
fi

mkdir -p "$runner_temp" || exit 1
status_file="$runner_temp/android-pr-status.env"
: > "$status_file" || exit 1
cd "$project_root/android-app" || exit 1

overall=0
./gradlew --version > "$runner_temp/android-pr-version.log" 2>&1
version_status=$?
cat "$runner_temp/android-pr-version.log" || overall=1
echo "version=$version_status" >> "$status_file" || exit 1
if [[ "$version_status" -ne 0 ]]; then
  overall=1
fi

run_check() {
  local name="$1"
  local status
  local tee_status
  local -a pipe_status
  shift
  echo "=== $name ==="
  "$@" 2>&1 | tee "$runner_temp/android-pr-$name.log"
  pipe_status=("${PIPESTATUS[@]}")
  status=${pipe_status[0]}
  tee_status=${pipe_status[1]:-1}
  if [[ "$status" -eq 0 && "$tee_status" -ne 0 ]]; then
    status=$tee_status
  fi
  echo "$name=$status" >> "$status_file" || return 1
  return "$status"
}

if [[ "$version_status" -eq 0 ]]; then
  if [[ -n "$test_filter" ]]; then
    run_check test ./gradlew --no-parallel --stacktrace --console=plain "$test_task" --tests "$test_filter" || overall=1
  else
    run_check test ./gradlew --no-parallel --stacktrace --console=plain "$test_task" || overall=1
  fi
  run_check lint ./gradlew --no-parallel --stacktrace --console=plain "$lint_task" || overall=1
  run_check assemble ./gradlew --no-parallel --stacktrace --console=plain "$assemble_task" || overall=1
fi

combined_failed=0
{
  echo "=== version ==="
  cat "$runner_temp/android-pr-version.log" || combined_failed=1
  for name in test lint assemble; do
    echo "=== $name ==="
    if [[ -f "$runner_temp/android-pr-$name.log" ]]; then
      cat "$runner_temp/android-pr-$name.log" || combined_failed=1
    else
      echo "No log was produced."
    fi
  done
} > "$runner_temp/android-pr-combined.log" || combined_failed=1
if [[ "$combined_failed" -ne 0 ]]; then
  overall=1
fi

cat "$status_file" || overall=1
exit "$overall"
