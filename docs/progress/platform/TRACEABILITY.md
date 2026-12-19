# PLATFORM — Traceability Charter v2

Snapshot: 2026-12-18 UTC. Matriks ini memisahkan keberadaan file, eksekusi CI, dan bukti runtime. Matriks bootstrap belum merupakan Completion Audit atau sertifikat DoD.

| Persyaratan v2 | Implementasi / bukti | Keadaan |
|---|---|---|
| Simpan prompt v2 utuh | `docs/agents/platform/MASTER_PROMPT.md`; SHA-256 `8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a` | Tersimpan byte-for-byte di `main` melalui PR #78/`177a045`; penanda akhir dan hash diverifikasi ulang |
| Memori serial PLATFORM | `docs/progress/platform/LEDGER.md`, `JOURNAL.md`, matriks ini | P-001–P-006, P-033–P-035 `DONE`; P-007 `IN_PROGRESS`; satu tugas aktif |
| Build/test melalui GitHub Actions | Workflow Guard/Rust/Oracle/Contract/Android yang sudah ada | Guard PR/post-merge untuk P-004 terbukti hijau; runtime native, oracle numerik, Android, dan rilis tidak disimpulkan dari run Guard |
| Pemeriksa kualitas B.9 | `.github/workflows/ci-guard.yml`, `.github/typos.toml`, `.github/markdownlint.json`, `.github/markdown-link-check.json`, `.editorconfig`, dan `scripts/check_prohibited_patterns.py` | PR #103/`ce34e6a` Guard `50451549535` dan post-merge `b7406df` Guard `50451636500` berhasil; scoped checks lulus, sedangkan temuan APP dialihkan ke Issue #102 |
| Penjaga ownership | `.github/ownership.yml`, `scripts/check_ownership.py`, `scripts/tests/test_ownership_guard.py`, dan `.github/workflows/ci-guard.yml` | Aktif dan teruji: PR #84/`2ad283f`, Guard `50438801384`, post-merge `50438866392`; uji negatif PR #83 ditolak dan ditutup |
| Android SDK API 37.1 | `.github/workflows/ci-android-sdk.yml`, `ci-android.yml`, `release.yml`, dan ADR `PLATFORM-0008` | SDK-only run `50439534402` dan post-merge Guard `50439623345` sukses; tidak ada klaim compile/test/lint/APK APP |
| Fixture Oracle diperluas | 18 kasus dasar di generator utama dan 14 kasus tambahan | Bukti artefak/schema saja; konformansi numerik Rust-vs-R tidak diklaim |
| QA langsung, E2E, performa | Workspace kontrak/QA yang ada, tetapi prerequisite runtime belum selesai | `TODO`/terblokir |
| Build Android native dan 16 KB ELF | CI bersyarat dan checker script | Tidak ada lulus build atau ELF/APK yang diklaim |
| Gate lisensi | Validator/workflow yang ada dan Issue laporan APP yang terbuka | Tidak ada lulus gate yang diklaim |
| Branch protection | Issue #3 | Belum terverifikasi; tidak ada klaim |
| Completion Audit akhir | Entry di LEDGER `P-030`–`P-032` | `TODO` |

## Audit perbedaan repository

Lampiran menyebut `akunaiku2-ux/FIXStatistik3-SikikAAAA`; Git remote dan branch yang ditetapkan adalah `akunaiku2-ux/Statistik2-SikikAAAA` pada `arena/0578af90-statistik2-sikikaaaa`. Repository FIX diperlakukan hanya sebagai referensi input. Tidak ada file, commit, PR, atau CI yang dibuat di repository tersebut.

## Memori prompt lama

`docs/agent-platform/MASTER-PROMPT.md` tetap sumber v1 (`4f1b5f61…`). CORE dan APP memiliki prompt/reference file mereka sendiri. Bagian A v2 belum dimigrasikan ke salinan bersama mereka karena memerlukan handoff kepemilikan dan pembaruan regression test byte-copy.

## Aturan audit penyelesaian

Saat penyelesaian, bandingkan setiap persyaratan dengan file yang dapat diperiksa dan hasil CI/runtime aktual. Catat langkah yang dilewati/deferred apa adanya; jangan mengubahnya menjadi bukti lulus.

## P-004 ownership guard

- Implementasi: `scripts/check_ownership.py`, `.github/ownership.yml`, `.github/workflows/ci-guard.yml`, dan `scripts/tests/test_ownership_guard.py`.
- Bukti lokal: 54 tes Python, pemeriksaan trailer Git aktual, dan validasi judul PR lulus.
- Uji negatif: PR #83 sengaja menolak path test milik PLATFORM; CI Guard `50438687925` gagal di ownership sesuai harapan dan PR ditutup tanpa merge. Rule sementara direvert di `a9b8a21`.
- Implementasi final: PR #84 squash-merged sebagai `2ad283fff35cfb7597325a02921b20f7eb2a8100`. Guard `50438801384` lulus pada head `26779c4`; post-merge Guard `50438866392` dan Status Monitor `50438866444` lulus pada `main`.
- Audit batas tugas menemukan delapan path PLATFORM-owned pada diff final dan tidak menemukan path CORE/APP yang diubah. Issue #82/#77 dicatat sebagai P-033/P-034; keduanya tetap `TODO`, bukan bukti selesai.

## Audit batas tugas P-004

- `git log origin/main --name-only` sejak merge P-003 diperiksa; changeset P-004 hanya menyentuh `.github/**`, `scripts/**`, dan dokumen PLATFORM.
- Request dari CORE tentang toolchain tetap terbuka melalui Issue #3; handoff Charter bersama tetap tidak dimigrasikan oleh PLATFORM ke path rekan.
- Tidak ada pelanggaran kepemilikan baru yang memerlukan Issue pelanggar pada changeset P-004. Temuan request #82/#77 telah dicatat sebagai tugas serial baru, bukan diabaikan.

## P-033 Android SDK minor API

- Persyaratan: Issue #82 meminta platform API 37.1 untuk verifikasi compile APP; path yang diubah hanya `.github/**`, tes PLATFORM, dan dokumen PLATFORM.
- Implementasi: `ci-android.yml` dan `release.yml` memasang `platforms;android-37.1`; `ci-android-sdk.yml` memverifikasi package listing dan `android.jar` tanpa memanggil Gradle/APK. Desain dicatat di ADR `PLATFORM-0008`.
- Bukti: 55 tes Python lokal dan YAML parse lulus; PR #86 final Guard `50439534424`, CI Android kondisional `50439534400`, dan SDK-only `50439534402` sukses pada head `156e4cb`. PR #86 digabung sebagai `497e7e0`; post-merge Guard `50439623345`, Android kondisional `50439623342`, dan Status Monitor `50439623382` sukses. Langkah APP pada run kondisional dilewati; raw log tidak tersedia karena `EOF`.
- Batas: P-033 `DONE` untuk provisioning PLATFORM; Issue #82 ditutup dengan referensi PR #86. Tidak ada klaim build APP, gate lisensi, atau rilis; P-005 adalah tugas serial berikutnya.

## P-005 peer development workflows

- `dev-rust` (`package`, `test_filter`, `features`): `.github/workflows/dev-rust.yml` dan `scripts/dev_rust.sh`; preflight workspace, Cargo test dengan lockfile, ringkasan PASS/FAILED/BLOCKED.
- `dev-oracle` (`method_id` atau `family`, `profile`): `.github/workflows/dev-oracle.yml`, `scripts/dev_oracle.sh`, `tools/oracle_r/generate_fixtures.R`, dan `scripts/check_contract_schema.py`; filter divalidasi, output runner unik, schema fixture divalidasi, dan kasus tanpa kecocokan gagal.
- `dev-android` (`variant`, `test_filter`): `.github/workflows/dev-android.yml` dan `scripts/dev_android.sh`; preflight wrapper/settings sebelum JDK/SDK, lalu unit test/lint/assemble sesuai varian.
- Kontrak dan batas bukti: `scripts/tests/test_dev_workflow_contract.py`, `docs/ci/README.md`, dan `tools/oracle_r/README.md`. 63 tes Python lokal setelah regression test path eksternal, shell syntax, YAML parse, dan pemeriksaan forwarding shell lulus. PR #90 final Guard `50440577361` serta post-merge Guard `50440709495`, Contract `50440709488`, Oracle `50440709584`, dan Status `50440709506` lulus.
- Perbaikan dispatch oracle: `scripts/check_contract_schema.py` sekarang menangani `fixtures-dir` di luar `ROOT` (seperti `runner.temp`) tanpa `relative_to` error. PR #94 digabung sebagai `0f342cc`; Guard `50443152609`, Contract `50443152516`, dan Oracle `50443152504` lulus pada head `4ad8736`; post-merge Guard `50443447723`, Contract `50443447748`, Oracle `50443447760`, dan Status `50443447713` lulus.
- Bukti manual aktual pada branch `4ad8736`: oracle exact `general.ttest.one_sample`/`neutral` run `50443273362` PASS; Rust run `50443289485` FAILED/BLOCKED sebelum test dengan lockfile tidak tersedia (Issue #14); Android run `50443291777` FAILED/BLOCKED di preflight karena wrapper/settings APP belum ada. Oracle pada `main` run `50443462254` juga PASS. P-005 `DONE` untuk penyediaan workflow dan fail-closed; tidak ada klaim tes Rust, build Android, atau konformansi numerik.

## P-035 QA lib target import (Issue #93)

- `main` `5fbd52c` memuat PR #91 dengan `rust-core/stat-ffi/Cargo.toml` `[lib] name = "statforge"`; Cargo mengikat import berdasarkan nama target lib, bukan package name `stat-ffi`.
- Perbaikan hanya pada `qa/contract-tests/src/lib.rs`, `qa/oracle-harness/src/lib.rs`, dan manifest QA terkait: seluruh pemanggilan `stat_ffi::` diganti menjadi `statforge::`; dependency diberi key eksplisit `statforge` dengan `package = "stat-ffi"`. Tidak ada file `rust-core/**` yang diubah oleh tugas ini.
- Regression test `test_qa_imports_follow_the_cdylib_library_target_name` menolak import lama, memeriksa dependency key, dan mencegah perbandingan `&&String`/`str` serta API `Value::is_bool` kembali. Diagnostic dispatch `50446732798` membuktikan langkah `dev-rust` normal lulus setelah update dependensi CORE; output diagnostik menemukan perbaikan compile `status.as_str()` dan line wrap rustfmt. Dispatch `50447100706` menemukan API boolean yang benar adalah `Value::is_boolean`; perbaikan ini telah diterapkan. PR CI head `2def860` lulus Guard `50447249434`, Rust `50447249359`, Contract `50447249357`, dan Oracle `50447249399`; Contract menjalankan live invariants/emit/schema validation dan Oracle menghasilkan harness report `17293152106`. P-035 `DONE`; tidak ada klaim numeric Rust-versus-R comparison atau Android build.

## P-034 Android license diagnostics and branch-selectable verification (Issue #77)

- Persyaratan: publikasikan excerpt Gradle/license yang terbatas dan ter-redact ke job summary serta Issue #77; jalankan unit test, lint, dan assemble secara independen; sediakan dispatch untuk PR source yang divalidasi; pertahankan gate lisensi fail-closed. Tidak mengubah `rust-core/**`, `android-app/**`, atau PR #96.
- Implementasi: `ci-android.yml`, `verify-android-pr.yml`, `scripts/verify_android_pr.sh`, dan `scripts/android_ci_diagnostics.py`. Source ref divalidasi terhadap open same-repository PR dan di-pin ke SHA head; runner/source checkout dipisahkan; validator lisensi dan renderer berasal dari checkout PLATFORM tepercaya. Test/lint/assemble tetap berjalan setelah license failure, sedangkan outcome `failure`, `skipped`, atau missing menolak PASS.
- Bukti aktual: PR #98/`a47b2ef` dan PR #99/`5945f13` digabung; Guard `50448713439` dan `50449080292` lulus. Run `50448830489` menghasilkan license/checks `failure`, artifact `17293309371`, summary/Issue #77 comments, dan final gate `failure`; run `50448780803` hanya `cancelled` dan tidak dihitung sebagai bukti final.
- Bukti final: regular CI `50449579191` pada PR #53 head `8a08172…` mengunggah artifact `17293754166` dan menerbitkan root cause `android-app/engine-bridge/build.gradle.kts:21` (`Provider instances` pada Android `SourceSet`) untuk license serta test/lint/assemble; gate akhir gagal. Dispatch `50449471025` pada `5945f13` juga mengunggah artifact `17294470658` dan menerbitkan diagnostik root cause. Issue #77 menerima handoff dan `BPLATFORM-0014` tetap `OPEN`.
- Batas: P-034 `DONE` untuk delivery diagnostik dan verifikasi independen, bukan build/lisensi lulus. Tidak ada file `android-app/**` yang diedit; perbaikan SourceSet Provider dan verifikasi Android/APK/ELF/license masih menunggu owner source. P-006 kini `DONE`; P-007 adalah tugas serial berikutnya yang `IN_PROGRESS`.

## P-006 objective B.9 repository quality gate

- Persyaratan: tambahkan pemeriksaan objektif B.9 ke `ci-guard` untuk spelling, EditorConfig, Markdown lint/link, dan A.12, dengan alat yang diverifikasi serta pemeriksaan ownership, secret/size, Conventional Commit PR-title, dan `Agent:` trailer yang tetap aktif.
- Implementasi: `ci-guard` memasang dan memverifikasi pinned `typos`, `editorconfig-checker`, `markdownlint-cli`, dan `markdown-link-check`; quality profiles dan EditorConfig/ignore dikomit; scanner A.12 serta regression tests mencakup changed-file/commit scope dan worktree artifact checks.
- Bukti lokal: 86/86 Python tests, YAML parse, 16/16 workflow `run` blocks melalui `bash -n`, scoped spelling/Markdown/A.12 checks, dan ownership validation untuk sepuluh path PLATFORM lulus. Scope replay menemukan sepuluh changed file dan satu Markdown file. EditorConfig release binary tidak dieksekusi lokal; tidak ada klaim eksekusi lokal.
- Bukti Actions: final PR #103 head `ce34e6a2b8d31ef7385fcc65ecc2be74b43b77f7` lulus Guard `50451549535`/job `155670619075`; PR #103 squash-merged sebagai `b7406df2135af62a754355dd33e2144bf4629386`; post-merge Guard `50451636500`/job `155670898257` dan Status Monitor `50451636509` berhasil pada `main`.
- Batas dan handoff: full A.12 scan menemukan 21 emoji code points pada `docs/progress/app-traceability.md` lines 3, 9–15, dan 21–27. File tersebut APP-owned; Issue #102 tetap terbuka dan tidak ada APP/CORE file yang diedit. P-034 tetap diagnostics-only dengan Issue #77/`BPLATFORM-0014` terbuka. P-006 `DONE` untuk gate kualitas repository, bukan bukti runtime Android, lisensi, atau rilis; P-007 adalah tugas serial berikutnya.

## P-007 README, Charter, and honest STATUS (partial)

- Persyaratan B.9: pertahankan `docs/CHARTER.md` sebagai salinan persis Bagian A, perbarui README/status, dan bangun `docs/STATUS.md` dari LEDGER/JOURNAL, hasil oracle, Issue, serta katalog metode tanpa mengarang status runtime.
- Implementasi parsial: `scripts/status.sh` memilih LEDGER v2 bila tersedia, mempertahankan fallback log lama, meringkas tugas aktif, dan menandai kegagalan baca GitHub secara eksplisit. Identifier Issue/PR/run ditulis sebagai teks agar STATUS tidak bergantung pada tautan eksternal saat rate limit. README menunjuk LEDGER serial dan mendokumentasikan gate B.9 serta prerequisites Android.
- Bukti lokal: integration regression test untuk pemilihan LEDGER v2 dan kegagalan GitHub lulus; generator aktual dijalankan dan `docs/STATUS.md` dihasilkan. Scoped `typos`, Markdownlint, Markdown link check, A.12, dan diff check lulus setelah perbaikan placeholder dan format ringkasan.
- Batas: percobaan salinan byte-exact Bagian A v2 menemukan `typos` pada `cips` serta MD029/MD031/MD040 pada salinan tersebut. Salinan v1 yang tervalidasi dan digest legacy dipertahankan; prompt v2/hash dan path CORE/APP tidak diubah. Issue #105 dan `BPLATFORM-0016` tetap terbuka. P-007 tetap `IN_PROGRESS`; tidak ada klaim migrasi bersama v2 selesai. PR #106/`593e0ce` telah diverifikasi melalui Guard `50452282853` serta post-merge Guard `50452336279` dan Status Monitor `50452336265`.
- Prerequisite ownership: Issue #89 diselesaikan melalui PR #108/`764d7bb` dengan pattern eksplisit untuk path v2 CORE dan regression test yang tetap menolak path legacy/peer. Guard `50453613420` lulus pada PR; post-merge Guard `50453682906` dan Status Monitor `50453682856` lulus pada `main`. Issue #89 ditutup, sedangkan Issue #105/`BPLATFORM-0016` tetap terbuka untuk keputusan sumber Charter bersama.
- Invariant sumber bersama: ekstraksi read-only membuktikan Bagian A v2 CORE dan PLATFORM byte-identical dengan SHA-256 `f670e58426277f117bdd5e40ad691801ba305dd9d2ca3753191aeb5360ded182`. Regression test baru menjaga digest prompt PLATFORM dan invariant tersebut tanpa mengubah `docs/CHARTER.md`, prompt peer, atau aturan B.9; migrasi v2 tetap belum diklaim.
