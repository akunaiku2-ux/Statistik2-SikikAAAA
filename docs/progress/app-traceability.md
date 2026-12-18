# APP — Traceability (matriks persyaratan → bukti)

> Diperbarui setiap unit kerja bermakna (A.3 poin 5 & 8). Status: ✅ terbukti · 🔄 dalam kerja · ⏳ terjadwal · 🚫 terhalang (dengan jalan keluar).

## A0 — Audit sandbox & studi desain

| Persyaratan (prompt) | Pewujud | Bukti / status |
|---|---|---|
| A3.5: master prompt tersimpan di repo sebagai memori | `docs/agent-app/MASTER-PROMPT.md` (+ kartu referensi) | PR #7 dimerge; SHA-256 `c8fc1aa1…` terverifikasi byte-identik (`cmp` + `sha256sum`) ✅ |
| B.8 A0: audit JDK/SDK/Gradle/emulator | `docs/progress/app.md` §audit | JDK 21.0.13 ✅; Gradle 9.9.4 ✅ (`gradle --version`); SDK android-36 + build-tools 36.0.0 ✅ (sdkmanager); emulator tidak ada → A.11 fallback dicatat ✅ |
| B.8 A0: pelajari 6 referensi B.3 | `docs/design/references/*.md` | 6/6 diakses & dibaca (Orion-Store, Rhythm, compose-samples, M3-Design-Kit, getartcraft.com, org storytold) ✅ |
| B.3: lisensi & atribusi per referensi | tiap file referensi | Orion-Store GPL-3.0, Rhythm GPL-3.0 (kode dilarang disalin); compose-samples & M3-Kit Apache-2.0; getartcraft/storytold = ide editorial saja ✅ |
| B.3: `docs/design/design-language.md` | file utuh | ditulis (token, tipografi+tnum, palet AA, bentuk, motion spring, komponen pill/editorial, alasan cocok statistik) ✅ |
| B.2: versi terverifikasi → ADR | `docs/adr/APP-0001-arsitektur-dan-versi.md` | matriks 16 komponen dengan sumber registry nyata; API M3E diverifikasi via kompilasi di A1 🔄 |
| B.7: cek rust-core & engine-bridge di main | scan `git ls-tree origin/main` | rust-core ada (PR #4 CORE), engine-bridge tidak ada → fallback "mesin belum terpasang" ✅ |

## A1 — Walking Skeleton

| Persyaratan | Pewujud | Bukti / status |
|---|---|---|
| Proyek Gradle lengkap (B.2) | `android-app/**` | 🔄 |
| `engine-api` A.7.2 + parser JSON | `engine-api/` | 🔄 |
| `EngineGatewayLoader` (refleksi) | `engine-api/.../EngineGatewayLoader.kt` | 🔄 |
| Tema M3E + navigasi adaptif 4 workspace | `core-designsystem/`, `app/` | ⏳ |
| Layar "mesin belum terpasang" | `app/` | ⏳ |
| Alur end-to-end dengan fake (tes) | `*/src/test/**FakeEngineGateway` | ⏳ |
| `assembleDebug` + tes hijau | bukti perintah nyata | ⏳ |

## A2–A7

Belum dimulai — diisi progresif (Data Studio, Analyze & Console, Output Studio, Model Canvas, Poles, Pengerasan + Completion Audit 2 putaran).
