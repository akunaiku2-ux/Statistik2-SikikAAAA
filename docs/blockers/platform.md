# PLATFORM — Blockers

## BPLATFORM-0001: License policy conflict
- Evidence: root LICENSE and GitHub repository metadata identify GPL-3.0; Rust workspace package metadata is GPL-3.0-only (kini juga workspace `qa/` mengikuti lisensi repo).
- Charter A.9 permits only a defined set of permissive licenses for APK dependencies and prohibits GPL/AGPL/LGPL linkage.
- Tracking: Issue #2. Release workflow memblokir rilis selama Issue #2 terbuka.
- Action: keep cargo-deny allowlist strict; do not silently change the root license or add a broad GPL exception.
- Status: OPEN.

## BPLATFORM-0002: Android project not yet on main
- Evidence: recursive main tree has no `android-app/` directory.
- Impact: no real APK can be built, no NativeEngineGateway can be integrated, and ELF 16 KB alignment cannot yet be tested against an APK.
- Action: implement CI/bridge when APP publishes the relevant API and Gradle project; do not create fake release artifacts. Scaffold `android-app/engine-bridge/` (PR #35) kini ada tetapi belum bisa dibangun tanpa root Gradle APP dan `:engine-api`; `NativeEngineGateway` sengaja tidak difabrikasi (Zero Stub).
- Status: OPEN.

## BPLATFORM-0003: Oracle/QA/contract paths — sebagian terselesaikan
- Evidence: `tools/oracle_r/` (PR #13) dan `contracts/v1/` (PR #12) kini ada di main dengan CI hijau (run #50226755210 success). `qa/` kini dibuat (oracle-harness + contract-tests) tetapi bukti CI-nya menunggu PR siklus ini.
- Impact yang tersisa: differential run numerik membutuhkan `run_method` di main (PR #6 CORE); E2E dan performa membutuhkan APK.
- Status: PARTIALLY RESOLVED — jalur R + skema + harness siap; perbandingan numerik dan E2E masih tertunda peer.

## BPLATFORM-0004: CI results pending — RESOLVED
- Evidence: puluhan run teramati langsung (CI Guard sukses berulang; CI Oracle #50226755210 success; CI Android skip kondisional sukses). Temuan sesi PLATFORM lain: pada PR #6 CORE, rustfmt/Clippy/unit tests lulus dan sisa kegagalan adalah `cargo-deny` akibat kebijakan lisensi GPL (Issue #2); lockfile generation di main gagal karena `serde 1.0.229` yanked (terlacak di Issue #14).
- Action: kegagalan cargo-deny dan resolusi yanked berada di jalur milik CORE/kebijakan lisensi; PLATFORM tidak mengubah `rust-core/**` dan tidak melonggarkan `deny.toml`.
- Status: RESOLVED (dengan temuan lintasan ke CORE tetap dipantau).

## BPLATFORM-0005: Native bridge inputs not ready
- Evidence: `rust-core/Cargo.lock` masih belum ada di main maupun di head PR #6 (diperiksa via `git ls-tree`). PR #6 menambahkan komit "core: name native library statforge for Android bridge" — arah perbaikan Issue #14 terlihat, tetapi lockfile belum di-commit.
- Impact: PLATFORM cannot pin UniFFI bindgen to the lockfile or consume the expected `libstatforge.so` output. The bridge build preflight fails closed.
- Tracking: Issue #14.
- Action: CORE to commit Cargo.lock and confirm the cdylib target name; PLATFORM executes the Android build once APP's Gradle project/API exists.
- Status: OPEN.
