# CORE-0006 — Direct dependency registry and license review

- Status: partial registry review; **not** a transitive license audit or Android build verification.
- Date: 2026-12-18.
- Branch: `agent-core/c1-runtime`.
- Scope: direct workspace dependencies declared in `rust-core/Cargo.toml`.

## Decisions and evidence

| Crate | Pinned version | Registry facts checked | Decision |
|---|---:|---|---|
| `nalgebra` | 0.35.0 | docs.rs package manifest reports edition 2024, MSRV 1.89.0, Apache-2.0; the workspace disables defaults and enables `std` only. | Retain. Apache-2.0 is permitted by Charter A.9. |
| `serde` | 1.0.230 | docs.rs lists 1.0.230 as the current published release; release metadata/source identifies the Serde project. The previous 1.0.229 line was yanked from crates.io (independently corroborated by downstream Cargo output and the explicit 1.0.229 → 1.0.230 remediation). | Pin 1.0.230; do not introduce a fresh lock resolution against yanked 1.0.229. |
| `serde_json` | 1.0.157 | docs.rs lists 1.0.157, published 2026-12-07; registry metadata reports MIT OR Apache-2.0 and MSRV 1.71. | Retain. |
| `uniffi` | 0.33.0 | docs.rs lists 0.33.0; the adjacent 0.32.1 package manifest explicitly declares MPL-2.0, and UniFFI 0.33.0 is within the same project line. The exact 0.33.0 manifest license field still needs a registry lockfile/SBOM confirmation. | Retain provisionally; exact metadata and Android compatibility remain unverified. |
| `proptest` | 1.12.0 | Checked previously: MSRV 1.88, MIT OR Apache-2.0; dev-only, defaults disabled, `std` only. | Retain as test-only dependency; not an APK runtime dependency. |

## Yanked Serde finding

The initial exact pin `serde = 1.0.229` was unsafe for a fresh dependency resolution because the 1.0.229 release line was yanked. Downstream evidence records Cargo warnings for `serde`, `serde_core`, and `serde_derive` 1.0.229 and successful lockfile migration to 1.0.230. The workspace pin is therefore corrected to `=1.0.230`. This is a source-level manifest correction only; no `Cargo.lock` has been generated here.

## Explicit limitations

- No `cargo tree`, `cargo metadata`, `cargo deny`, `cargo license`, SBOM, or lockfile has been produced.
- Transitive dependency license expressions and feature-unified graphs have not been checked.
- No `aarch64-linux-android` compilation has run; no claim is made about NEON acceleration or Android linker compatibility.
- This ADR is not evidence of a passing Cargo build or test.

## References

- nalgebra 0.35.0 manifest: https://docs.rs/crate/nalgebra/0.35.0/source/Cargo.toml.orig
- serde 1.0.230 package: https://docs.rs/crate/serde/1.0.230
- serde_json 1.0.157 package: https://docs.rs/crate/serde_json/1.0.157
- UniFFI 0.33.0 package: https://docs.rs/crate/uniffi/0.33.0
- Proptest 1.12.0 package: https://docs.rs/crate/proptest/1.12.0
