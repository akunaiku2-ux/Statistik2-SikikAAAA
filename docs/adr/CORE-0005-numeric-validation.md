# CORE-0005 — Numerical validation and reference data

- Status: test source and fixture committed; tests are not executed yet.
- Branch: `agent-core/c1-runtime`.
- Date: 2026-12-18.

## NIST StRD Norris known-answer fixture

The repository now includes `rust-core/stat-linalg/tests/data/nist_norris.csv`, a two-column reduction of the 36 `y,x` observations in the NIST/ITL StRD Norris linear-regression dataset.

Provenance:
- NIST dataset page: https://www.itl.nist.gov/div898/strd/lls/data/Norris.shtml
- NIST certified values: https://www.itl.nist.gov/div898/strd/lls/data/LINKS/v-Norris.shtml
- ASCII source copy retrieved from SciPy's NIST regression test fixture: https://github.com/scipy/scipy/blob/main/scipy/stats/tests/data/nist_linregress/Norris.dat

Certified values used by the test:
- n = 36
- intercept = -0.262323073774029
- slope = 1.00211681802045
- R-squared = 0.999993745883712

The test uses absolute tolerances of 1e-10 for intercept, slope, R-squared, and residual standard deviation. The residual standard deviation is computed from SSE/(n-p) with n=36 and p=2. This is a known-answer test for the current OLS outputs; standard errors and the full ANOVA table are not implemented by the current solver.

## Property-based testing

- Added `proptest = 1.12.0` as a workspace dependency and as a dev-dependency of `stat-linalg` only, with default features disabled and only `std` enabled. This avoids optional fork/timeout/bit-set features. It is not a normal/runtime dependency and is not intended to be packaged in the APK.
- Published crate documentation lists version 1.12.0 (2026-10-10) and MSRV 1.88; workspace MSRV is 1.89. The registry metadata listing reports dual license MIT OR Apache-2.0.
- Property test uses fixed `RngSeed::Fixed(20261218)`, 128 cases, and disables failure persistence to make runs reproducible and avoid unreviewed generated files.
- Property: for generated full-rank affine designs, OLS recovers the generating intercept/slope within tolerance and residuals are approximately orthogonal to the intercept and predictor columns.

References:
- Proptest 1.12.0 docs/changelog: https://docs.rs/crate/proptest/1.12.0
- Deterministic seed API: https://docs.rs/proptest/latest/proptest/test_runner/enum.RngSeed.html

## Verification state

Neither the NIST known-answer test nor the proptest property has been executed. The source is ready for the GitHub-hosted runner requested in Issue #3. No result is reported as passed until Cargo actually runs it.
