# Changelog

Semua perubahan penting dicatat menggunakan format Keep a Changelog. Versi rilis mengikuti SemVer; belum ada versi stabil yang diklaim.

## [Unreleased]

### Added

- Prompt Charter v2 PLATFORM dan memori tugas serial pada `docs/agents/platform/` dan `docs/progress/platform/`.
- Templat Issue/PR, konfigurasi editor, ignore rules, serta panduan kontribusi dan keamanan.
- Label `blocker`, `contract`, `oracle-failure`, `perf-regression`, dan `release`.

### Fixed

- Job rilis tidak lagi memulihkan cache Cargo dan menonaktifkan cache Gradle agar dependensi diverifikasi dari state runner yang bersih.
