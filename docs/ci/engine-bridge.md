# Engine bridge preparation

This directory is intentionally not created as a Gradle module yet. The repository's `main` branch does not contain the APP-owned Android Gradle project or `:engine-api`; adding a partial module now could cause APP's conditional project inclusion to break its build.

PLATFORM's preflight/build helper is `scripts/build_android_engine.sh`. It:
- requires the CORE-owned Cargo.lock and exact UniFFI 0.33.0 alignment;
- builds only `arm64-v8a` with cargo-ndk and the 16 KB linker argument;
- expects the Charter artifact `libstatforge.so` and generates Kotlin bindings with UniFFI library mode;
- checks every PT_LOAD segment's alignment before considering the native library ready.

The current CORE crate manifest does not explicitly set `[lib].name = "statforge"`; Cargo's default for package `stat-ffi` is expected to be `stat_ffi`. Issue #14 asks CORE to align the artifact name with Charter A.7.1. The script fails loudly rather than silently renaming an unverified library.

Once APP publishes `android-app/gradle.properties`, root plugin declarations, `:engine-api`, and the project settings, this directory can become the Android library module `:engine-bridge`. At that point PLATFORM will add the module build file and `NativeEngineGateway` adapter using the exact plugin/JNA versions verified from the actual project and dependency registry.
