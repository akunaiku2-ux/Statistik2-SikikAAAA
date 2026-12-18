# APP — Progress Log

## Status saat ini

- Fase aktif: **A0 — Audit sandbox & studi desain.**
- Master prompt AGEN-2 APP tersimpan di repo: `docs/agent-app/MASTER-PROMPT.md` (SHA-256 `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7`, 40.196 bytes, diverifikasi byte-identik dengan dokumen pemilik). Kartu referensi: `docs/agent-app/MASTER-PROMPT-REFERENCE.md`.
- Kondisi awal `main`: hanya `LICENSE`. Branch CORE (`agent-core/bootstrap`, `agent-core/c1-foundation`) dan PR #1 milik AGEN-1 tidak disentuh.
- Branch kerja: `agent-app/master-prompt` → PR ke `main` (merge mandiri sesuai izin pemilik).

## Audit lingkungan sandbox (2026-12-18, putaran pertama)

| Alat | Status |
|---|---|
| `git` | Tersedia (2.43+/CLI) |
| JDK | OpenJDK 21.0.13 (Debian) — memenuhi AGP modern |
| Gradle | Belum ada → akan memakai Gradle Wrapper yang diunduh sendiri |
| Android SDK | Tidak ada (`ANDROID_HOME` kosong) → akan diunduh via `dl.google.com` |
| Emulator | Tidak ada → tes UI memakai Robolectric/Compose JVM per A.11; tes emulator diserahkan ke CI PLATFORM |
| Jaringan shell | **AKTIF** (github.com, services.gradle.org, dl.google.com terverifikasi HTTP 200) — berbeda dari catatan sandbox CORE |
| Resource | 2 vCPU, 4.1 GB RAM, ±8 GB disk bebas |

Langkah A0 berikutnya: unduh Android SDK cmdline-tools + platform + build-tools, unduh Gradle, verifikasi versi AGP/Kotlin/Compose Material 3 Expressive dari sumber nyata (Google Maven), tulis `docs/design/design-language.md`, `docs/design/references/*`, `docs/adr/APP-0001-arsitektur-dan-versi.md`, `docs/progress/app-traceability.md`.

## Pemindaian siklus (A.6)

- Issue terbuka berlabel `for:app`: belum ada (issue #2 lisensi repo dan #3 request toolchain ditujukan ke PLATFORM/CORE).
- `docs/requests/from-core/`: ada permintaan CORE ke PLATFORM untuk toolchain CI — tidak menuntut aksi APP.
- `rust-core/` dan `android-app/engine-bridge/` belum ada di `main` → fallback B.7 aktif: membangun penuh terhadap `EngineGateway` + layar "mesin belum terpasang".
