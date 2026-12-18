# PLATFORM-0003 — R oracle baseline

- Status: Accepted for an independent development-time oracle; 2026-12-18.
- Context: CORE runtime has an OLS path under active development, but there is not yet a merged runtime harness on main. Charter B.5 asks PLATFORM to establish independent references beginning with NIST and common general methods.
- Decision: use base R `stats` plus the bundled `datasets` package for OLS, one-sample t-test, and one-way ANOVA. Use `jsonlite` only to serialize fixtures. Download the official NIST/ITL StRD Longley ASCII file during CI; keep NIST certified regression values separately from the R oracle's actual estimates.
- NIST source: https://itl.nist.gov/div898/strd/lls/data/Longley.shtml and https://itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat. NIST identifies Longley as 16 observations, six predictors, high difficulty, and publishes certified coefficients, residual standard deviation, R-squared, and ANOVA statistics.
- Non-NIST smoke cases: `datasets::sleep` (group 1, one-sample test against zero) and `datasets::PlantGrowth` (one-way ANOVA). These are explicitly labeled R-bundled reference cases, not NIST-certified datasets.
- Reproducibility: fixture requests use fixed seed 0; deterministic classical methods do not consume random numbers. The CI action's R dependency setup includes package caching. Third-party action tags were resolved to commit SHA `1e03434f9fdf4224c0fdecbfa86c12cc9505979a` before pinning.
- Scope boundary: CI generates and uploads oracle fixture JSON, but no Rust-vs-R differential test is claimed until a QA harness can call the real Rust JSON entry point. R remains dev-time only and is never linked into APK artifacts.
