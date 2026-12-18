#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
MANIFEST="$ROOT/rust-core/Cargo.toml"
LOCK="$ROOT/rust-core/Cargo.lock"
ANDROID_PROPS="$ROOT/android-app/gradle.properties"
OUT="$ROOT/android-app/engine-bridge/build/native/jniLibs"
BINDINGS_OUT="$ROOT/android-app/engine-bridge/build/generated/uniffi"
BINDGEN_CONFIG="$ROOT/android-app/engine-bridge/uniffi.toml"

fail() { echo "ERROR: $*" >&2; exit 2; }

[[ -f "$MANIFEST" ]] || fail "Rust workspace not found: $MANIFEST"
[[ -f "$LOCK" ]] || fail "rust-core/Cargo.lock is required for reproducible UniFFI version resolution (CORE-owned; see Issue #14)."
[[ -f "$BINDGEN_CONFIG" ]] || fail "PLATFORM UniFFI binding config is missing: $BINDGEN_CONFIG"
command -v cargo >/dev/null 2>&1 || fail "cargo is required."
command -v cargo-ndk >/dev/null 2>&1 || fail "cargo-ndk is required; install it in the CI/dev toolchain."
CARGO_NDK_VERSION=$(cargo-ndk --version 2>&1)
[[ "$CARGO_NDK_VERSION" == *"4.1.2"* ]] || fail "cargo-ndk version mismatch: $CARGO_NDK_VERSION (expected 4.1.2)."
command -v uniffi-bindgen >/dev/null 2>&1 || fail "uniffi-bindgen 0.33.0 is required."
command -v readelf >/dev/null 2>&1 || fail "readelf is required for ELF alignment verification."

LOCK_UNIFFI=$(awk '
  /^name = "uniffi"/ { found=1; next }
  found && /^version = / { gsub(/"/, "", $3); print $3; exit }
  found && /^\[/ { found=0 }
' "$LOCK")
[[ "$LOCK_UNIFFI" == "0.33.0" ]] || fail "Cargo.lock UniFFI version is '$LOCK_UNIFFI'; expected exactly 0.33.0."

BINDGEN_VERSION=$(uniffi-bindgen --version 2>&1)
[[ "$BINDGEN_VERSION" == *"0.33.0"* ]] || fail "uniffi-bindgen version mismatch: $BINDGEN_VERSION"

MIN_SDK=26
if [[ -f "$ANDROID_PROPS" ]]; then
  PROP_MIN=$(sed -n 's/^statforge\.minSdk=//p' "$ANDROID_PROPS" | tail -n1)
  [[ -z "$PROP_MIN" ]] || MIN_SDK="$PROP_MIN"
fi
[[ "$MIN_SDK" =~ ^[0-9]+$ ]] || fail "statforge.minSdk must be an integer."

mkdir -p "$OUT" "$BINDINGS_OUT"
export CARGO_NDK_PLATFORM="$MIN_SDK"
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-C link-arg=-Wl,-z,max-page-size=16384"

cd "$ROOT/rust-core"
cargo ndk -t arm64-v8a -o "$OUT" build --release --locked -p stat-ffi

LIB="$OUT/arm64-v8a/libstatforge.so"
if [[ ! -f "$LIB" ]]; then
  echo "Native libraries emitted by cargo-ndk:" >&2
  find "$OUT" -type f -name '*.so' -print >&2 || true
  fail "Expected libstatforge.so. CORE must expose the Charter A.7.1 cdylib name; see Issue #14."
fi

# UniFFI 0.33.0 auto-detects a positional .so as library mode. Its --library
# option is a deprecated boolean flag, not an option that takes the library path.
uniffi-bindgen generate --language kotlin --out-dir "$BINDINGS_OUT" \
  --config "$BINDGEN_CONFIG" --no-format "$LIB"
find "$BINDINGS_OUT" -type f -name '*.kt' -print -quit | grep -q . || fail "UniFFI did not emit Kotlin sources."

# A missing package override must fail here, before Gradle compiles the bridge.
[[ -d "$BINDINGS_OUT/id/statforge/bridge" ]] || fail "UniFFI bindings are not under id/statforge/bridge; check android-app/engine-bridge/uniffi.toml."
PACKAGE_LINES=$(grep -R -h --include='*.kt' '^package ' "$BINDINGS_OUT" || true)
[[ -n "$PACKAGE_LINES" ]] || fail "Generated Kotlin sources have no package declaration."
while IFS= read -r package_line; do
  [[ "$package_line" == "package id.statforge.bridge" ]] || fail "Unexpected generated Kotlin package: $package_line"
done <<< "$PACKAGE_LINES"

LOAD_ALIGNMENTS=$(readelf -lW "$LIB" | awk '$1 == "LOAD" { print $NF }')
[[ -n "$LOAD_ALIGNMENTS" ]] || fail "No PT_LOAD segments found in $LIB."
while IFS= read -r align; do
  value=${align#0x}
  [[ "$value" =~ ^[0-9a-fA-F]+$ ]] || fail "Unrecognized PT_LOAD alignment: $align"
  (( 16#$value >= 16384 )) || fail "PT_LOAD alignment $align is below 0x4000 in $LIB."
done <<< "$LOAD_ALIGNMENTS"

echo "Built and inspected $LIB; all PT_LOAD segments meet 16 KB alignment."
echo "Kotlin bindings generated under $BINDINGS_OUT."
