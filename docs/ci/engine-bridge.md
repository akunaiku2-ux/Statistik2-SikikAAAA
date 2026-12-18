# Engine bridge preparation

The PLATFORM-owned module directory now exists at `android-app/engine-bridge/` with a conditional Gradle library build file. APP's `settings.gradle.kts` is expected to include the module only when its build file exists, as specified by Charter A.7.2.

## Implemented in this preparation PR

- Uses the Android library plugin alias supplied by APP's version catalog; PLATFORM does not select or override AGP/Kotlin versions.
- Reads `statforge.minSdk` and `statforge.compileSdk` from APP's Gradle properties.
- Attaches `buildNativeEngine` to `preBuild`; it skips when `rust-core/` is absent or when CORE has not committed `rust-core/Cargo.lock`. This keeps an ordinary APP debug build independent of an unavailable native engine; main APK release is gated separately and fails closed without the bridge.
- When prerequisites exist, the task invokes `scripts/build_android_engine.sh`, which requires the lockfile, cargo-ndk 4.1.2, UniFFI 0.33.0, the expected `libstatforge.so`, and 16 KB ELF segment alignment. The module adds both `build/native/jniLibs` and `build/generated/uniffi` to its main Android source sets so generated `.so` and Kotlin bindings participate in compilation.
- `android-app/engine-bridge/uniffi.toml` is a PLATFORM-owned global override for the `statforge` Rust library namespace. It pins Kotlin `package_name = "id.statforge.bridge"` and `cdylib_name = "statforge"`; the build script passes it with `--config` and rejects any generated package other than `id.statforge.bridge`. The script uses the positional `.so` source required by UniFFI 0.33.0 rather than the deprecated boolean `--library` flag.
- JNA 5.19.1 is conditionally added when APP's `:engine-api` project is available. UniFFI's official Kotlin Gradle guide states JNA 5.12.0 or newer is required. JNA's Maven metadata declares LGPL-2.1-or-later OR Apache-2.0; the APP license report must explicitly select Apache-2.0 to comply with Charter A.9. See Issue #22. [Official UniFFI Gradle guide](https://mozilla.github.io/uniffi-rs/latest/kotlin/gradle.html).

## Why NativeEngineGateway is not yet present

The current `main` branch still does not contain the APP-owned Gradle wrapper or `:engine-api`. APP PR #33 has added the Charter `EngineGateway`/`EngineSession` interfaces on its branch. CORE PR #6 has added most Charter A.7.1 UniFFI exports on its branch, but the committed Cargo.lock is still absent and several non-statistical operations remain unconditional `E_METHOD_NOT_IMPLEMENTED` stubs (tracked in Issue #40). The generated Kotlin binding artifact is therefore not yet available for a verified compile. PLATFORM will not guess generated class names or add a production stub.

The CORE-owned `rust-core/Cargo.toml` pins UniFFI 0.33.0, but `rust-core/Cargo.lock` is not yet available on `main`; the module skips the native build until that reproducibility prerequisite exists. Issue #14 tracks the lockfile and native artifact handoff.

## Verification boundary

The module has not yet been built by Gradle because the APP wrapper is not on `main`; the native build also remains blocked on CORE's committed Cargo.lock. PR #41 decouples native build verification from the Gradle wrapper and uploads the native/binding artifact when both bridge modules and the lockfile are present. No APK/ELF alignment pass is claimed yet.
