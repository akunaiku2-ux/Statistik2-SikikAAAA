# QA — pengujian independen (milik PLATFORM, Charter B.5–B.6)

Workspace Cargo terpisah dari `rust-core/` agar gerbang QA berjalan
independen dari mesin inti. Semua crate di sini bergantung ke
`rust-core/stat-ffi` lewat path, sehingga selalu menguji *keluaran nyata*
mesin yang sama dengan yang dikirim ke Android — bukan tiruan.

| Crate | Fungsi | Status |
|---|---|---|
| `oracle-harness` | Memuat fixture R dari `tools/oracle_r/fixtures/**`, mencocokkan setiap `method_id` dengan katalog mesin hidup, dan menulis laporan JSON dengan status jujur per kasus (Charter B.5). | Aktif. Perbandingan numerik R-vs-Rust aktif otomatis setelah CORE C1 runtime (`run_method`/`Job`) masuk `main`. |
| `contract-tests` | Invarian kontrak atas string jembatan hidup (`engine_info`, `list_methods`, sesi): bentuk JSON, konsistensi katalog↔engine_info, format ID, unik, tanpa kebocoran `panicked at`, sesi berbeda (Charter B.6). Mode `--emit-dir` menyalurkan JSON mentah ke validasi skema Python. | Aktif untuk permukaan yang tersedia di `main` hari ini. Invarian `run_method`/Job/poll/batal ≤1 dtk/determinisme seed menyusul setelah runtime C1 bergabung; dicatat di `docs/progress/platform-traceability.md`, tidak disimulasikan. |

## Menjalankan

```sh
# dari root repo; butuh fixture R (jalankan generate_fixtures.R lebih dulu)
cargo run --manifest-path qa/Cargo.toml -p oracle-harness -- \
  --fixtures-dir tools/oracle_r/fixtures --report /tmp/oracle-report.json

# invarian kontrak atas mesin hidup + emit JSON untuk validasi skema
cargo run --manifest-path qa/Cargo.toml -p contract-tests -- --emit-dir /tmp/engine-outputs
python scripts/validate_engine_outputs.py /tmp/engine-outputs

# gerbang penuh (sama dengan CI)
cargo fmt    --manifest-path qa/Cargo.toml --all -- --check
cargo clippy --manifest-path qa/Cargo.toml --workspace --all-targets -- -D warnings
cargo test   --manifest-path qa/Cargo.toml --workspace
cargo generate-lockfile --manifest-path qa/Cargo.toml
cargo deny   --manifest-path qa/Cargo.toml check
```

## Status jujur `oracle-harness`

- `not_implemented` — katalog berstatus `planned`; mesin akan mengembalikan `E_METHOD_NOT_IMPLEMENTED` (bukan kegagalan).
- `missing_from_catalog` — fixture untuk ID yang belum ada di katalog; dilaporkan untuk DoD katalog-lengkap C1 milik CORE (bukan kegagalan harness).
- `pending_engine_interface` — ID berstatus `implemented` tetapi build mesin belum mengekspos `run_method`; perbandingan diferensial menyusul.
- `invalid_fixture` / `invalid_catalog` — satu-satunya status yang menghasilkan exit code 1.
- Nol fixture = lulus jujur dengan catatan (bukan klaim perbandingan).

Lingkungan R hanya dijalankan di CI/dev (Charter A.9); tidak ada R/GPL yang
ditautkan ke APK. Fixture yang dihasilkan diunggah sebagai artefak CI
(retensi 7 hari) dan divalidasi terhadap
`contracts/v1/oracle-fixture.schema.json`.
