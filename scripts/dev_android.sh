#!/usr/bin/env bash
set -euo pipefail

mode="${1:-run}"
if [[ "$mode" != "run" && "$mode" != "--preflight" ]]; then
  echo "dev-android: usage: dev_android.sh [--preflight]" >&2
  exit 2
fi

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
    echo "dev-android: variant must be debug or release; no Gradle task was run." >&2
    exit 2
    ;;
esac

if [[ ! -x android-app/gradlew ]]; then
  echo "dev-android: executable android-app/gradlew is required; no Gradle task was run." >&2
  exit 1
fi
if [[ ! -f android-app/settings.gradle.kts && ! -f android-app/settings.gradle ]]; then
  echo "dev-android: Android settings file is required; no Gradle task was run." >&2
  exit 1
fi

if [[ "$mode" == "--preflight" ]]; then
  echo "dev-android: project preflight passed for $variant"
  exit 0
fi

cd android-app
./gradlew --version
if [[ -n "$test_filter" ]]; then
  ./gradlew --no-parallel "$test_task" --tests "$test_filter"
else
  ./gradlew --no-parallel "$test_task"
fi
./gradlew --no-parallel "$lint_task" "$assemble_task"
