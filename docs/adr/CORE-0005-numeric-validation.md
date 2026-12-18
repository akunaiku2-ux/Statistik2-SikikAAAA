# CORE-0005 — Numerical validation and reference data

- Status: GitHub-hosted tests executed and passed; broader numerical methods remain planned.
- Branch: `agent-core/c1-runtime`.
- Date: 2026-12-18.

## NIST StRD Norris known-answer fixture

The repository includes `rust-core/stat-linalg/tests/data/nist_norris.csv`, a two-column reduction of the 36 `y,x` observations in the NIST/ITL StRD Norris linear-regression dataset.

Provenance:
- NIST dataset page: https://www.itl.nist.gov/div898/strd/lls/data/Norris.shtml
- NIST certified values: https://www.itl.nist.gov/div898/strd/lls/data/LINKS/v-Norris.shtml
- ASCII source copy retrieved from SciPy's NIST regression test fixture: https://github.com/scipy/scipy/blob/main/scipy/stats/tests/data/nist_linregress/Norris.dat

Certified values used by the test:
- n = 36
- intercept = -0.262323073774029
- slope = 1.00211681802045
- R-squared = 0.999993745883712
- residual standard deviation = 0.884796396144373

The known-answer test checks intercept, slope, R-squared, and residual standard deviation with absolute tolerance 1e-10. Residual standard deviation is computed from SSE/(n-p), n=36 and p=2. This validates current OLS outputs; standard errors and the full ANOVA table remain unimplemented.

## Property-based testing

- `proptest = 1.12.0` is a workspace dependency and a dev-dependency of `stat-linalg` only, with default features disabled and only `std` enabled. It is not a normal/runtime dependency and is not intended to be packaged in the APK.
- Published crate documentation lists MSRV 1.88; workspace MSRV is 1.89. Registry metadata reports MIT OR Apache-2.0.
- Property test uses fixed `RngSeed::Fixed(20261218)`, 128 cases, and disables failure persistence.
- Property: for generated full-rank affine designs, OLS recovers the generating intercept/slope within tolerance and residuals are approximately orthogonal to the intercept and predictor columns.

References:
- Proptest 1.12.0 docs/changelog: https://docs.rs/crate/proptest/1.12.0
- Deterministic seed API: https://docs.rs/proptest/latest/proptest/test_runner/enum.RngSeed.html

## Extreme finite-value hardening

- Descriptive moments now normalize observations by the maximum absolute input before calculating central moments. This avoids intermediate overflow when the final statistic is representable.
- Quantile interpolation uses a sign-aware stable formula.
- An explicit `EngineError::NumericOverflow` is returned when a requested statistic (for example sample SD or IQR) exceeds the finite f64 range; FFI maps this to schema-shaped `E_INTERNAL` rather than serializing NaN/Inf.
- Column profile unique counts use numeric equality so `-0.0` and `0.0` are one unique value.
- Sparkline binning scales values when `max-min` overflows, preserving correct bins for extreme finite ranges.

## Verification

GitHub CI Rust run #33 executed all 35 unit tests successfully: 6 `stat-data`, 5 `stat-engine`, 17 `stat-ffi`, and 7 `stat-linalg`. The NIST known-answer test, fixed-seed property test, large finite mean, symmetric extreme values, overflow error, signed-zero uniqueness, and extreme sparkline tests all passed. `cargo fmt --check` and Clippy also passed.

This is not a complete numerical-method suite: QR, Cholesky, Eigen, standard errors, ANOVA, fuzzing, and broader benchmarks remain open.
