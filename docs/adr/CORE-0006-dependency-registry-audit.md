# CORE-0006 — Direct dependency registry and license review

- Status: partial registry and CI dependency-policy review; workspace license decision and Android build verification remain blocked.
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

The initial workspace pin `serde = 1.0.229` was yanked and was corrected to `=1.0.230`. The yanked-version warnings still visible in CI run #20 occurred during installation of the separate `cargo-deny` tool (its own install lockfile), not in the application workspace graph. The workspace's `cargo-deny` advisory check completed `advisories ok`.

## Explicit limitations

- GitHub CI Rust run #20 executed `cargo-deny` 0.22.3 against the resolved workspace graph. Results: `advisories ok`, `bans ok`, `sources ok`, `licenses FAILED`.
- Run #18 initially rejected path-only workspace dependencies as wildcard bans. CORE added exact `version = "=0.1.0"` constraints to the internal path dependencies; run #20 confirms `bans ok`.
- The remaining license failures identify the five local workspace crates as `GPL-3.0-only`, inherited from `workspace.package.license`; `deny.toml` intentionally does not allow GPL. This is the open PLATFORM decision in Issue #2, not a third-party transitive license finding.
- No `Cargo.lock` is committed; CI creates an ephemeral resolution during `cargo test`. No SBOM or committed lockfile artifact has been produced.
- Third-party license/advisory/source checks did not report rejected crates in run #20, but the overall license gate remains red because of the workspace's own GPL metadata.
- No `aarch64-linux-android` compilation has run; no claim is made about NEON acceleration or Android linker compatibility.
- The Rust workspace build, Clippy, and unit tests passed on GitHub Actions; this does not constitute C1 acceptance or Android verification.

## References

- nalgebra 0.35.0 manifest: https://docs.rs/crate/nalgebra/0.35.0/source/Cargo.toml.orig
- serde 1.0.230 package: https://docs.rs/crate/serde/1.0.230
- serde_json 1.0.157 package: https://docs.rs/crate/serde_json/1.0.157
- UniFFI 0.33.0 package: https://docs.rs/crate/uniffi/0.33.0
- Proptest 1.12.0 package: https://docs.rs/crate/proptest/1.12.0
