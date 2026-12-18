# CI/CD — kondisi awal

## Workflow yang aktif pada branch bootstrap

- `ci-rust.yml`: menjalankan format, Clippy, unit test, dan cargo-deny untuk workspace Rust yang memang sudah ada.
- `ci-guard.yml`: lint workflow dengan actionlint, parsing YAML, enforcement kepemilikan branch, pemindaian pola secret sederhana, dan batas ukuran file.

## Trigger dan kuota

- Push hanya ke `main`; pull request hanya bila targetnya `main`.
- `paths` membatasi Rust CI ke `rust-core/**` dan `qa/**` saja; perubahan konfigurasi saja tidak membangun ulang Rust.
- Concurrency memakai workflow + ref dan membatalkan pekerjaan lama pada ref yang sama.
- Semua job memiliki timeout.
- Belum ada cache Gradle atau R karena direktori/proyeknya belum ada pada `main`. Cache Cargo memakai Swatinem/rust-cache.
- Belum ada emulator atau artefak build sehingga belum ada matrix ABI maupun retention artefak.
- Oracle, contract runtime, Android, ELF, dan release workflows ditambahkan saat path dan kontrak implementasinya tersedia, bukan sebagai placeholder yang berpura-pura menguji.

## Troubleshooting

Buka tab Actions pada PR. Jika `CI Guard` gagal, periksa pesan actionlint/YAML atau path yang melanggar ownership. Jika `CI Rust` gagal pada cargo-deny, periksa lisensi dan advisory; GPL-3.0 pada metadata workspace saat ini sengaja tidak diizinkan dan ditangani oleh Issue #2.
