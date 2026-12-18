# QA — pengujian independen (PLATFORM, Charter B.5–B.6)

Workspace Cargo ini terpisah dari `rust-core/` dan hanya digunakan pada CI/dev. Ia tidak ditautkan ke APK. Kedua crate memakai `rust-core/stat-ffi` melalui path sehingga, ketika dijalankan, mereka memeriksa keluaran FFI nyata, bukan test double.

| Crate | Fungsi | Batas bukti saat ini |
|---|---|---|
| `oracle-harness` | Memuat fixture R, mencocokkan `method_id` dan status dengan katalog mesin hidup, lalu menulis laporan JSON per kasus. | Readiness/classification harness. Status `pending_engine_interface` berarti belum ada perbandingan angka Rust-vs-R. |
| `contract-tests` | Memeriksa `engine_info`, `list_methods`, konsistensi katalog, format/keunikan ID, teks panic, dan ID sesi berbeda. Mode `--emit-dir` mengeluarkan JSON FFI untuk validasi skema Python. Tes juga memastikan seluruh 121 ID beku dari `contracts/v1/method-registry.json` (turunan Charter A.8) hadir di katalog hidup. | Menguji hanya permukaan FFI yang benar-benar tersedia; Job/poll/cancel/determinisme dan validasi request menunggu runtime lengkap di `main`. |

## Menjalankan

Dari root repository, setelah `rust-core/Cargo.lock` tersedia:

```sh
cargo generate-lockfile --manifest-path qa/Cargo.toml
cargo fmt --manifest-path qa/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path qa/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --locked --manifest-path qa/Cargo.toml --workspace

cargo run --locked --manifest-path qa/Cargo.toml -p oracle-harness -- \
  --fixtures-dir tools/oracle_r/fixtures --report /tmp/oracle-report.json
cargo run --locked --manifest-path qa/Cargo.toml -p contract-tests -- --emit-dir /tmp/engine-outputs
python scripts/validate_engine_outputs.py /tmp/engine-outputs
```

CI melewati Clippy/test/runtime harness secara eksplisit jika lockfile CORE belum ada (Issue #14); validasi schema dan generator R tetap berjalan. Cargo lockfile QA yang dihasilkan runner diunggah sebagai artefak 7 hari, bukan dianggap sebagai lockfile yang sudah dikomit.

## Status jujur oracle-harness

- `not_implemented`: katalog menyatakan metode `planned`; ini bukan kegagalan.
- `missing_from_catalog`: fixture mengacu pada ID yang belum ada di katalog.
- `pending_engine_interface`: katalog menyatakan metode `implemented`, tetapi jalur runtime `run_method`/Job untuk perbandingan numerik belum tersedia pada build yang diuji.
- `invalid_fixture` / `invalid_catalog`: input rusak; menghasilkan exit code 1.
- Nol fixture: exit code 0 dengan catatan zero-case, bukan klaim konformansi.

R hanya dijalankan di CI/dev. Tidak ada R/GPL yang ditautkan ke APK. Fixture R divalidasi terhadap `contracts/v1/oracle-fixture.schema.json` dan diunggah dengan retensi tujuh hari.
