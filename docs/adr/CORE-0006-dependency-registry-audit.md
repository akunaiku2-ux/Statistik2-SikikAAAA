# CORE-0006 — Direct dependency registry and license review

- Status: partial registry and CI dependency-policy review; workspace license decision and Android build verification remain blocked.
- Date: 2026-12-18.
- Branch: `agent-core/c1-runtime`.
- Scope: direct workspace dependencies declared in `rust-core/Cargo.toml`.

## Decisions and evidence

| Crate | Pinned version | Registry facts checked | Decision |
|---|---:|---|---|
| `nalgebra` | 0.35.0 | docs.rs package manifest reports edition 2024, MSRV 1.89.0, Apache-2.0; workspace disables defaults and enables `std` only. | Retain. |
| `serde` | 1.0.230 | Previous 1.0.229 was yanked; workspace exact pin corrected to 1.0.230. | Retain 1.0.230. |
| `serde_json` | 1.0.157 | docs.rs lists 1.0.157, published 2026-12-07; registry metadata reports MIT OR Apache-2.0 and MSRV 1.71. | Retain. |
| `uniffi` | 0.33.0 | docs.rs lists 0.33.0; cargo-deny's resolved graph reports no third-party license rejection for UniFFI or its transitive packages. Exact package license expression still needs a committed lockfile/SBOM record. | Retain provisionally. |
| `proptest` | 1.12.0 | MSRV 1.88, MIT OR Apache-2.0; dev-only, defaults disabled, `std` only. | Retain as test-only dependency. |

## Yanked Serde finding

The initial workspace pin `serde = 1.0.229` was yanked and was corrected to `=1.0.230`. Warnings about yanked Serde 1.0.229 seen during CI were emitted while installing the separate `cargo-deny` tool (its own installer lockfile), not by the application workspace dependency scan. Workspace `cargo-deny` reports `advisories ok`.

## CI dependency-policy evidence

GitHub CI Rust run #35 on synchronized PR head `911594eab0744502b0e54f26bcbed6776d60a543` ran cargo-deny 0.22.3:
- `advisories ok`
- `bans ok`
- `sources ok`
- `licenses FAILED`

Run #18 initially rejected internal path dependencies without explicit versions as wildcard bans. CORE added exact `version = "=0.1.0"` constraints to all internal path dependencies; run #20 and run #33 confirm `bans ok`.

The remaining license errors identify the five local workspace crates (`stat-data`, `stat-engine`, `stat-ffi`, `stat-lang`, `stat-linalg`) as `GPL-3.0-only`, inherited from `workspace.package.license`. `deny.toml` intentionally does not allow GPL. This is the PLATFORM decision in Issue #2, not a third-party transitive dependency rejection. CORE will not alter `LICENSE`, workspace license metadata, or the allowlist without an explicit legal decision.

## Remaining limitations

- No `Cargo.lock` is committed and no runner artifact exposes the ephemeral resolution. PLATFORM's Android build script requires `rust-core/Cargo.lock` and verifies UniFFI 0.33.0 from it; see Issue #14.
- No SBOM is committed. The cargo-deny graph scan is evidence for advisories/bans/sources and third-party license acceptance, but does not replace a committed lockfile/SBOM.
- No `aarch64-linux-android` compilation or ELF 16 KB inspection has run. CI Android run #9 skipped all Android steps because the APP Gradle wrapper/settings are not present.
- Rust format, Clippy, and all 35 unit tests passed in CI run #33; this does not constitute C1 acceptance or Android verification.

## References

- nalgebra 0.35.0 manifest: https://docs.rs/crate/nalgebra/0.35.0/source/Cargo.toml.orig
- serde 1.0.230 package: https://docs.rs/crate/serde/1.0.230
- serde_json 1.0.157 package: https://docs.rs/crate/serde_json/1.0.157
- UniFFI 0.33.0 package: https://docs.rs/crate/uniffi/0.33.0
- Proptest 1.12.0 package: https://docs.rs/crate/proptest/1.12.0
