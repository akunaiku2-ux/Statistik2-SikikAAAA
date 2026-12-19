# NIST StRD — Norris linear regression fixture

This fixture contains the 36 observed `y,x` pairs from the NIST/ITL Statistical Reference Dataset (StRD), Norris, for the linear model (y = \beta_0 + \beta_1 x + e).

- Official dataset page: https://www.itl.nist.gov/div898/strd/lls/data/Norris.shtml
- Official certified values: https://www.itl.nist.gov/div898/strd/lls/data/LINKS/v-Norris.shtml
- Byte-for-byte source mirror used to retrieve the ASCII observations: https://github.com/scipy/scipy/blob/main/scipy/stats/tests/data/nist_linregress/Norris.dat

Certified reference values:
- Observations: 36
- Intercept: -0.262323073774029
- Slope: 1.00211681802045
- R-squared: 0.999993745883712
- Residual standard deviation: 0.884796396144373

The fixture is stored as a minimal two-column CSV to keep the numerical test independent of a general-purpose CSV parser. Preserve the NIST provenance when moving or transforming this file. The official NIST StRD page describes this as a 36-observation linear least-squares dataset and publishes certified regression results.
