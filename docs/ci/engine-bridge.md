# Engine bridge preparation

The PLATFORM-owned module directory now exists at `android-app/engine-bridge/` with a conditional Gradle library build file. APP's `settings.gradle.kts` is expected to include the module only when its build file exists, as specified by Charter A.7.2.

## Implemented in this preparation PR

- Uses the Android library plugin alias supplied by APP's version catalog; PLATFORM does not select or override AGP/Kotlin versions.
- Reads `statforge.minSdk` and `statforge.compileSdk` from APP's Gradle properties.
- Attaches `buildNativeEngine` to `preBuild`; it skips when `rust-core/` is absent or when CORE has not committed `rust-core/Cargo.lock`. This keeps an ordinary APP build independent of an unavailable native engine.
- When prerequisites exist, the task invokes `scripts/build_android_engine.sh`, which requires the lockfile, cargo-ndk 4.1.2, UniFFI 0.33.0, the expected `libstatforge.so`, and 16 KB ELF segment alignment.
- JNA 5.19.1 is conditionally added when APP's `:engine-api` project is available. UniFFI's official Kotlin Gradle guide states JNA 5.12.0 or newer is required. JNA's Maven metadata declares LGPL-2.1-or-later OR Apache-2.0; the APP license report must explicitly select Apache-2.0 to comply with Charter A.9. See Issue #22. [Official UniFFI Gradle guide](https://mozilla.github.io/uniffi-rs/latest/kotlin/gradle.html).

## Why NativeEngineGateway is not yet present

The current `main` branch does not contain the APP-owned Android Gradle project or `:engine-api`. The current CORE `stat-ffi` crate exports only `engine_info`, `list_methods`, `new_session`, and a session ID accessor; it does not expose the complete Charter A.7.1 API. Therefore a compiling 1:1 `NativeEngineGateway` cannot yet be implemented without inventing generated binding symbols or creating a production stub. This PR deliberately does neither.

The CORE-owned `rust-core/Cargo.toml` pins UniFFI 0.33.0, but `rust-core/Cargo.lock` is not yet available on `main`; the module skips the native build until that reproducibility prerequisite exists. Issue #14 tracks the lockfile and native artifact handoff.

## Verification boundary

The module has not yet been built by Gradle because the APP project is not on `main`. Its native task has not produced a shared library, and no APK/ELF alignment pass is claimed. Once APP publishes the API and Gradle project and CORE publishes the full FFI surface plus lockfile, PLATFORM will implement the adapter and run the Android build gates.
