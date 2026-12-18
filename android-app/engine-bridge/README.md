# StatForge engine-bridge (PLATFORM)

This is the PLATFORM-owned Android library module. APP includes it conditionally from
`settings.gradle.kts` when this directory contains `build.gradle.kts`.

## Build behavior

- Uses APP's `libs.plugins.android.library` alias and the shared
  `statforge.minSdk` / `statforge.compileSdk` Gradle properties; it does not declare
  or override AGP/Kotlin plugin versions.
- The `buildNativeEngine` task is attached to `preBuild`. It skips when
  `rust-core/` is absent or when CORE has not committed `rust-core/Cargo.lock`.
  Once both exist, it invokes `scripts/build_android_engine.sh`, which enforces
  the exact UniFFI version from the manifest/lockfile and verifies every ELF
  PT_LOAD alignment is at least 16 KB. The PLATFORM-owned `uniffi.toml` global
  override targets the `statforge` Rust library namespace, generates Kotlin in
  `id.statforge.bridge`, and is passed explicitly with `--config`; the script
  audits the generated package before Gradle can compile it.
- Release workflow gates remain fail-closed; skipping the native build is not
  evidence that a usable native engine exists.
- JNA 5.19.1 is declared only when APP's `:engine-api` project is present.
  UniFFI's official Kotlin integration guide requires JNA 5.12.0 or newer.
  JNA is dual-licensed; the APP license report must explicitly select the
  Apache-2.0 option for this dependency to satisfy Charter A.9. See Issue #22.

## Current integration boundary

The module intentionally does not yet contain `NativeEngineGateway`. CORE's
current `stat-ffi` exports only `engine_info`, `list_methods`, and session
creation/session ID; it does not yet expose the complete Charter A.7.1 methods.
APP's `:engine-api` interface is also not yet present on `main`. Implementing
an adapter against guessed generated symbols or a missing Kotlin interface would
create a production stub and violate the zero-stub rule.

Once the exact APP API and CORE UniFFI exports are available, PLATFORM will add
the 1:1 `NativeEngineGateway` adapter and compile-time integration tests.
