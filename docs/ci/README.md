# CI/CD — workflow, kuota, dan batas bukti

## Workflow aktif

- `.github/workflows/ci-guard.yml`: actionlint, YAML, ownership, secret-pattern, ukuran berkas, tes Python PLATFORM, dan tes checker ELF dengan fixture ELF/APK sementara. Entry point shell PLATFORM harus executable; mode tersebut diuji agar workflow tidak gagal karena permission denied.
- `.github/workflows/ci-rust.yml`: deteksi perubahan workspace; Rust fmt/Clippy/test/cargo-deny untuk CORE; format/Clippy/test workspace QA bila lockfile CORE tersedia; unggah lockfile runner sebagai artefak 7 hari. Perubahan `ci-rust.yml` sendiri memasang stable Rust dan mencatat versi `rustc`, Cargo, rustfmt, dan Clippy, tetapi tidak memaksa fmt/Clippy/test CORE hanya karena workflow berubah.
- `.github/workflows/ci-oracle.yml`: catat versi R dan `jsonlite`, jalankan generator R (target 32 kasus deterministik setelah ekspansi 2026-12-18), validasi fixture JSON, lalu coba lockfile CORE sementara untuk perubahan runtime; readiness harness berjalan bila resolusi berhasil. PR #72 CI Oracle run #50242363543 lulus generation/schema/coverage; runtime harness ditunda karena crate yanked Issue #14. Workflow juga dapat dijalankan manual dan sekali seminggu, dan perubahan schema fixture/validator memicu validasi ulang. Hanya blocker versi yanked yang dikenal ditunda secara eksplisit.
- `.github/workflows/ci-contract.yml`: validasi skema dan contoh selalu; coba lockfile CORE sementara untuk perubahan runtime dan jalankan tes kontrak FFI hidup bila resolusi berhasil; blocker yanked yang dikenal dilaporkan sebagai defer.
- `.github/workflows/ci-android.yml`: Gradle/JVM/assemble hanya bila wrapper/settings APP tersedia; license report menggunakan `--no-parallel --stacktrace` untuk kompatibilitas/diagnostik multi-project Gradle 9 dan mengunggah log 7 hari; build native dapat berjalan lebih awal bila kedua modul bridge dan Cargo.lock tersedia. Setup SDK memakai `platforms;android-37.1`. Pada readiness native, log juga mencatat revisi NDK dari `source.properties`, target Rust `aarch64-linux-android`, serta versi `cargo-ndk` dan `uniffi-bindgen` aktual.
- `.github/workflows/ci-android-sdk.yml`: workflow SDK-only untuk perubahan workflow, `gradle.properties`, build script, dan version catalog APP. Memasang dan memeriksa `platforms;android-37.1` serta `android.jar`, lalu menulis ringkasan; tidak menjalankan Gradle/APK. Run PR #86 `50439534402` sukses; ini bukan bukti build APP.
- `.github/workflows/release.yml`: APK hanya ketika proyek Android siap; license report menggunakan `--no-parallel --stacktrace` dan mengunggah log diagnostik 7 hari; gate lisensi/bridge tetap fail-closed. Release tidak memakai cache Cargo dan menjalankan `setup-gradle` dengan `cache-disabled: true` agar dependensi diverifikasi dari state runner yang bersih.
- `.github/workflows/status-monitor.yml`: mencatat versi `gh`, lalu membuat ringkasan status pada branch `agent-platform/status-report`.

## Workflow development untuk rekan

- `.github/workflows/dev-rust.yml`: dispatch `package`, `test_filter`, dan `features`; menjalankan `cargo test` dengan lockfile, bukan hanya mencatat versi toolchain.
- `.github/workflows/dev-oracle.yml`: dispatch `method_id`, `family`, dan `profile`; generator menulis hanya fixture yang cocok ke direktori runner sementara, lalu schema memvalidasi semua fixture terpilih. Filter kosong tetap menghasilkan fixture penuh; filter tanpa kecocokan gagal.
- `.github/workflows/dev-android.yml`: dispatch `variant` (`debug`/`release`) dan `test_filter`; menjalankan unit tests, lint, dan assemble hanya ketika wrapper/settings APP benar-benar ada.
- Workflow `dev-*` hanya memakai `workflow_dispatch` agar tidak menambah run PR yang sudah ditangani workflow CI utama; CI Guard tetap memvalidasi YAML, shell, dan tes kontrak pada PR. Preflight memeriksa workspace/filter sebelum toolchain mahal dipasang. Ringkasan menulis `PASS` hanya setelah seluruh langkah yang relevan berhasil, sedangkan prerequisite hilang atau kegagalan menulis `FAILED/BLOCKED`. Tidak ada status lulus yang dibuat oleh no-op.
- `.github/workflows/verify-android-pr.yml` menyediakan verifier Android untuk branch PR melalui dispatch dari ref PLATFORM yang tepercaya. Input `source_ref` harus cocok dengan branch PR terbuka pada repository yang sama dan dicheckout sebagai SHA head yang divalidasi; checkout runner dan source dipisahkan, repository/PR bersifat read-only, permission issue write hanya untuk diagnostik kegagalan, dan tidak ada secret yang dipakai. Skrip verifier, validator lisensi, serta renderer diagnostik berasal dari checkout PLATFORM, bukan dari branch APP. Audit lisensi dan test/lint/assemble dijalankan independen; log dan status diunggah sebagai artefak 7 hari serta dirangkum di job summary. Kegagalan lisensi dan checks dipublikasikan sebagai excerpt ter-redact ke Issue #77. Gate akhir workflow ini maupun CI Android tetap fail-closed: outcome `failure`, `skipped`, atau missing tidak boleh menghasilkan PASS. Renderer mempertahankan konteks `What went wrong`/`Caused by` serta status akhir dalam batas baris/karakter, dan concurrency verifier tidak membatalkan run yang sedang berjalan ketika dispatch rekan datang.
- Generator oracle menghormati `ORACLE_FIXTURE_OUT`, `DEV_METHOD_ID`, `DEV_FAMILY`, dan `DEV_PROFILE`; perilaku default CI tetap menulis `tools/oracle_r/fixtures` dan tetap membutuhkan minimal 32 kasus pada workflow CI Oracle.

## Bukti versi toolchain

Diagnostik versi dicatat sebelum perintah yang mengonsumsi toolchain. Ini meningkatkan keterlacakan Issue #3; pencatatan versi Rust/R/`gh` bukan bukti bahwa fmt/test CORE, konformansi numerik, Android NDK/arm64, atau verifikasi ELF 16 KB telah dijalankan. Langkah native Android tetap bersyarat pada kedua modul bridge dan `rust-core/Cargo.lock` yang tersedia.

## Trigger dan penghematan kuota

- Pull request hanya ditargetkan ke `main`; push berat dibatasi dengan path filter per teknologi. Oracle memiliki jadwal mingguan terpisah untuk refresh penuh fixture yang tersedia; PR tetap memakai filter path.
- Concurrency menggunakan workflow + ref dan membatalkan run lama pada PR/ref yang sama. Workflow rilis tidak membatalkan rilis yang sedang berjalan.
- Setiap job memiliki timeout; permissions default read-only kecuali workflow rilis.
- Cache Cargo hanya dipakai pada workspace Rust/QA yang benar-benar berubah; R menggunakan cache bawaan `r-lib/actions/setup-r-dependencies`; Gradle menggunakan `gradle/actions/setup-gradle@v4` ketika wrapper tersedia. Khusus job rilis, cache Cargo tidak dipasang dan cache Gradle dinonaktifkan dengan `cache-disabled: true`; cache PR/main tetap dipakai sesuai teknologi yang terdeteksi.
- Android workflow hanya dipicu oleh `android-app/**`, `rust-core/**`, skrip build/alignment Android, dan tes validator lisensi Gradle; tes Python QA umum tidak memicu build Android.
- Release workflow hanya dipicu perubahan Android/Rust, skrip build/alignment, validator lisensi, dan tes validator tersebut; tes Python QA umum tidak memicu build rilis pada push `main`. Push tag `v*` tetap memicu workflow karena filter path tidak diterapkan pada tag push ([GitHub Actions event filters](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)).
- Artefak Cargo lockfile, QA lockfile, oracle fixtures, native bridge, dan APK memakai retensi pendek (7 hari).

## Cargo lockfile dan QA runtime

CORE wajib mengirim `rust-core/Cargo.lock` ke `main`. CI Rust mencoba menghasilkan lockfile bila belum ada dan mengunggah hasil runner agar dapat diperiksa, tetapi artefak CI bukan pengganti lockfile yang dikomit. Issue #14 melacak handoff ini.

Workspace `qa/` adalah workspace dev-time terpisah dan tidak ditautkan ke APK. Karena bergantung pada `rust-core/stat-ffi`, CI Oracle/Contract mencoba menghasilkan lockfile CORE sementara ketika perubahan menyentuh `rust-core/**`, `qa/**`, fixture R, method registry, atau validator keluaran. Jika resolusi gagal khusus karena versi crate yanked pada baseline (Issue #14), runtime harness ditunda dan job tetap menjalankan R/schema checks dengan status skip eksplisit; kegagalan resolusi lain tetap menggagalkan job. CI Rust mengunggah lockfile runner 7 hari, tetapi artefak itu bukan pengganti lockfile yang dikomit. QA Clippy/test di CI Rust tetap menunggu lockfile CORE yang tersedia.

Saat lockfile tersedia:
- `qa/oracle-harness` memuat fixture R dan mencocokkan ID/status metode terhadap katalog FFI hidup; fixture yang ID-nya tidak ada di katalog adalah kegagalan kontrak.
- `qa/contract-tests` memeriksa `engine_info`, katalog, seluruh 121 ID beku Charter A.8, sesi, format ID, konsistensi status, dan kebocoran teks panic.
- Perbandingan numerik Rust-vs-R dan invarian Job/poll/cancel/determinisme baru boleh diklaim setelah entry point `run_method`/Job tersedia di `main` dan harness benar-benar menjalankannya. Saat ini status `pending_engine_interface` dilaporkan jujur; belum ada klaim konformansi numerik.

## Android bridge readiness

Tiga kondisi dideteksi secara terpisah:
1. APP Gradle wrapper/settings — mengaktifkan JDK, Gradle cache, JVM tests, lint, dan APK debug.
2. Kedua modul `:engine-bridge` dan `:engine-api` — mengaktifkan jalur native.
3. `rust-core/Cargo.lock` — mengaktifkan build Rust Android, UniFFI binding generation, verifikasi ELF 16 KB, dan artefak native.

Dengan demikian, native `.so` dan binding Kotlin dapat dibangun/diunggah sebelum wrapper APP tersedia, selama modul bridge dan lockfile sudah ada. Gradle source set bridge memasukkan direktori generated UniFFI Kotlin dan jniLibs. Pada push `main`, APK release gagal tertutup jika bridge atau lockfile belum siap. Saat ini belum ada APK maupun verifikasi ELF 16 KB.

## Audit lisensi Gradle

APP harus menyediakan laporan lengkap untuk setiap dependency runtime APK. Field `licenses` menyimpan seluruh alternatif SPDX yang dideklarasikan; jika lebih dari satu, `selected_license` wajib menyatakan pilihan distribusi APK. Pilihan harus merupakan anggota `licenses` dan masuk allowlist Charter A.9. JNA harus memilih `Apache-2.0` secara eksplisit. Laporan hilang, pilihan tidak dikenal, atau pilihan copyleft menggagalkan gate. Issue #22 melacak tugas laporan milik APP.

Kegagalan license report pada PR dipublikasikan sebagai excerpt terbatas dan ter-redact ke job summary serta Issue #77 untuk PR dari repository yang sama. Test, lint, dan assembleDebug tetap dijalankan secara independen melalui `scripts/verify_android_pr.sh`; gate akhir tetap gagal bila license report atau verifikasi PR tidak lulus. Artefak blob tetap diunggah, tetapi summary/Issue tidak bergantung pada kemampuan sandbox mengunduh blob tersebut. Dispatch `verify-android-pr` juga menjalankan license report pada SHA PR yang divalidasi dengan validator PLATFORM tepercaya agar diagnostics tersedia sebelum PR APP disinkronkan dengan workflow CI terbaru.

`cargo-deny` hanya memeriksa dependency workspace mesin Rust yang masuk ke jalur APK. Workspace QA tidak dimasukkan ke APK dan tidak dipakai untuk melonggarkan allowlist produksi. Root repository masih memiliki konflik GPL di Issue #2; release tetap diblokir.

## Troubleshooting

- CI Guard: baca pesan actionlint/YAML atau jalur yang melanggar ownership.
- Rust: periksa tahap pertama yang gagal; kegagalan resolusi `serde 1.0.229` yang yanked pada baseline dicatat di Issue #14.
- Oracle/contract: bedakan fixture/schema pass dari runtime harness skip; lihat job summary.
- Android: bila Gradle steps skip, periksa keberadaan `android-app/gradlew`; bila native steps skip, periksa kedua modul bridge dan `rust-core/Cargo.lock`.
- Status monitor: branch `agent-platform/status-report` diperbarui otomatis. Pengaturan repository saat ini membatasi Actions membuat PR baru; workflow menyediakan compare URL bila tidak ada PR status terbuka.

- `release.yml` memperlakukan push tag `v*` sebagai intent rilis eksplisit: bila executable `android-app/gradlew` atau settings belum ada, job gagal tertutup alih-alih sukses sebagai no-op. Push `main` non-tag tetap dapat melewati rilis ketika proyek APP belum siap.
- Release workflow memblokir Issue #2/#14/#22/#40/#68, membuat catatan rilis dari tiga dokumen progres agen, menghasilkan `SHA256SUMS`, dan hanya memublikasikan tag dengan `--verify-tag`; tanpa signing secret, tag menjadi prerelease debug-signed.

- Android SDK setup uses `android-actions/setup-android@v4.0.4` with explicit `platform-tools platforms;android-37.1`; v4 no longer requests Google's removed `tools` package. JDK setup uses `actions/setup-java@v6.3.0` (Node 24) with Java 17 and problem matchers. The SDK-only workflow verifies the minor platform without claiming an APP build; APP compile and license-report issues remain tracked separately.
- CI Android and release also run non-masking SDK diagnostics (`ANDROID_SDK_ROOT`, Java, and `sdkmanager --version`) with `always()` so a future setup failure remains visible without hiding the original error. This does not count as an Android SDK or Gradle pass.

## Repository quality gate (B.9)

`ci-guard` installs and verifies pinned `typos`, `editorconfig-checker`, `markdownlint-cli`, and `markdown-link-check` tools before running them. A missing or incompatible tool fails the installation step; it is not silently treated as a pass. Node 22 is provisioned for the Markdown tools.

Spelling, EditorConfig, Markdown lint, and link checks cover changed files. The Markdown profile disables only legacy line-length, spacing, table-style, and first-heading rules that predate this gate; other lint rules remain enabled. The A.12 scanner also covers commit messages in the PR range and scans artifact paths across the worktree. This changed-file scope prevents PLATFORM from rewriting unrelated legacy findings in peer-owned documents. A finding in a peer-owned path requires an Issue for that owner; it is not an invitation to edit that path.

The objective A.12 scanner covers emoji, actionable `TODO`/`FIXME` markers without an Issue reference, `*.orig`/`*.bak` files, and `temp/`/`misc/`/`old/` directories. Ledger status cells and inline-code references are not actionable source markers. An actionable marker must include an Issue number or an `/issues/<number>` reference.

The pre-existing APP-owned emoji findings in `docs/progress/app-traceability.md` are tracked in Issue #102. PLATFORM has not edited that APP-owned file. The EditorConfig profile includes four-space indentation for Python to match the existing Python sources.
