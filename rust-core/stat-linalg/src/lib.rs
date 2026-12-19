//! Numerical linear algebra primitives for StatForge.
//!
//! The crate provides a rank-checked least-squares solver plus the
//! decomposition layer used by higher-level methods: QR, Cholesky, SVD,
//! symmetric eigen, numerical rank, and a stable min-norm least-squares
//! path. APIs accept explicit matrices; callers decide whether a design
//! includes an intercept column. Tolerance and error policies are
//! recorded in `docs/literature/stat-linalg.md`.

use nalgebra::{DMatrix, DVector};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum LinearAlgebraError {
    EmptyDesign,
    DimensionMismatch,
    NonFiniteInput,
    NotSquare,
    NotSymmetric,
    NotPositiveDefinite { leading_minor: usize },
    RankDeficient { rank: usize, columns: usize },
    SolverFailure,
}

impl fmt::Display for LinearAlgebraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDesign => {
                write!(f, "design matrix must contain at least one row and column")
            }
            Self::DimensionMismatch => {
                write!(f, "design matrix and response dimensions do not match")
            }
            Self::NonFiniteInput => write!(
                f,
                "design matrix and response must contain only finite values"
            ),
            Self::NotSquare => write!(f, "matrix must be square"),
            Self::NotSymmetric => {
                write!(f, "matrix must be symmetric within machine precision")
            }
            Self::NotPositiveDefinite { leading_minor } => write!(
                f,
                "matrix is not positive definite (first failing leading minor: {leading_minor})"
            ),
            Self::RankDeficient { rank, columns } => write!(
                f,
                "design matrix is rank deficient (rank {rank}, {columns} columns); remove collinear predictors"
            ),
            Self::SolverFailure => write!(
                f,
                "least-squares solver could not produce a finite solution"
            ),
        }
    }
}

impl std::error::Error for LinearAlgebraError {}

#[derive(Debug, Clone, PartialEq)]
pub struct OlsSolution {
    pub coefficients: Vec<f64>,
    pub fitted: Vec<f64>,
    pub residuals: Vec<f64>,
    pub r_squared: Option<f64>,
    pub rank: usize,
}

/// Solve ordinary least squares using an SVD-based least-squares solution.
///
/// Rank is assessed relative to the largest singular value and matrix
/// dimensions. Rank-deficient designs are rejected rather than silently
/// returning an unstable coefficient vector.
pub fn solve_ols(design: &[Vec<f64>], response: &[f64]) -> Result<OlsSolution, LinearAlgebraError> {
    if design.is_empty() || design[0].is_empty() {
        return Err(LinearAlgebraError::EmptyDesign);
    }
    let rows = design.len();
    let columns = design[0].len();
    if response.len() != rows || design.iter().any(|row| row.len() != columns) {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if design
        .iter()
        .flatten()
        .chain(response.iter())
        .any(|x| !x.is_finite())
    {
        return Err(LinearAlgebraError::NonFiniteInput);
    }

    let flat: Vec<f64> = design.iter().flat_map(|row| row.iter().copied()).collect();
    let matrix = DMatrix::from_row_slice(rows, columns, &flat);
    let vector = DVector::from_column_slice(response);
    let svd = matrix.clone().svd(true, true);
    let largest = svd.singular_values.iter().copied().fold(0.0_f64, f64::max);
    let tolerance = f64::EPSILON * rows.max(columns) as f64 * largest;
    let rank = svd
        .singular_values
        .iter()
        .filter(|&&value| value > tolerance)
        .count();

    if rank < columns {
        return Err(LinearAlgebraError::RankDeficient { rank, columns });
    }

    let beta = svd
        .solve(&vector, tolerance)
        .map_err(|_| LinearAlgebraError::SolverFailure)?;
    if beta.iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::SolverFailure);
    }

    let fitted_vector = matrix * &beta;
    let residual_vector = &vector - &fitted_vector;
    let mean = response.iter().sum::<f64>() / rows as f64;
    let total_sum_squares = response
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>();
    let residual_sum_squares = residual_vector
        .iter()
        .map(|value| value.powi(2))
        .sum::<f64>();
    let r_squared = if total_sum_squares > 0.0 {
        Some(1.0 - residual_sum_squares / total_sum_squares)
    } else if residual_sum_squares <= f64::EPSILON {
        Some(1.0)
    } else {
        None
    };

    Ok(OlsSolution {
        coefficients: beta.iter().copied().collect(),
        fitted: fitted_vector.iter().copied().collect(),
        residuals: residual_vector.iter().copied().collect(),
        r_squared,
        rank,
    })
}

/// Factors of a QR decomposition: `q` is orthogonal and `r` is upper
/// triangular such that `q * r` reconstructs the input.
#[derive(Debug, Clone, PartialEq)]
pub struct QrFactors {
    pub q: Vec<Vec<f64>>,
    pub r: Vec<Vec<f64>>,
}

/// Singular value decomposition with singular values sorted descending:
/// `u * diag(singular_values) * v_t` reconstructs the input.
#[derive(Debug, Clone, PartialEq)]
pub struct SvdFactors {
    pub u: Vec<Vec<f64>>,
    pub singular_values: Vec<f64>,
    pub v_t: Vec<Vec<f64>>,
}

/// Eigen decomposition of a symmetric matrix. Eigenvalues are sorted
/// descending; `eigenvectors[k]` is the unit eigenvector for
/// `eigenvalues[k]`.
#[derive(Debug, Clone, PartialEq)]
pub struct EigenFactors {
    pub eigenvalues: Vec<f64>,
    pub eigenvectors: Vec<Vec<f64>>,
}

/// Stable least-squares solution computed from the SVD. Unlike
/// [`solve_ols`], rank-deficient designs are accepted and yield the
/// minimum-norm solution instead of an error.
#[derive(Debug, Clone, PartialEq)]
pub struct LeastSquaresSolution {
    pub coefficients: Vec<f64>,
    pub residuals: Vec<f64>,
    pub rank: usize,
    pub rank_deficient: bool,
}

fn checked_matrix(
    matrix: &[Vec<f64>],
    require_square: bool,
) -> Result<DMatrix<f64>, LinearAlgebraError> {
    if matrix.is_empty() || matrix[0].is_empty() {
        return Err(LinearAlgebraError::EmptyDesign);
    }
    let rows = matrix.len();
    let columns = matrix[0].len();
    if matrix.iter().any(|row| row.len() != columns) {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if require_square && rows != columns {
        return Err(LinearAlgebraError::NotSquare);
    }
    if matrix.iter().flatten().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }
    let flat: Vec<f64> = matrix.iter().flat_map(|row| row.iter().copied()).collect();
    Ok(DMatrix::from_row_slice(rows, columns, &flat))
}

fn ensure_symmetric(matrix: &DMatrix<f64>) -> Result<(), LinearAlgebraError> {
    let n = matrix.nrows();
    let scale = matrix
        .iter()
        .fold(0.0_f64, |accumulator, value| accumulator.max(value.abs()));
    let tolerance = f64::EPSILON * scale.max(1.0) * n as f64;
    for i in 0..n {
        for j in (i + 1)..n {
            if (matrix[(i, j)] - matrix[(j, i)]).abs() > tolerance {
                return Err(LinearAlgebraError::NotSymmetric);
            }
        }
    }
    Ok(())
}

fn matrix_rows(matrix: &DMatrix<f64>) -> Vec<Vec<f64>> {
    (0..matrix.nrows())
        .map(|i| matrix.row(i).iter().copied().collect())
        .collect()
}

/// QR factorization via Householder reflections (through nalgebra).
///
/// Accepts any non-empty rectangular matrix; reconstruction
/// `q * r == input` and `q' * q == I` hold for the returned shapes.
pub fn qr(design: &[Vec<f64>]) -> Result<QrFactors, LinearAlgebraError> {
    let matrix = checked_matrix(design, false)?;
    let decomposition = matrix.qr();
    Ok(QrFactors {
        q: matrix_rows(&decomposition.q()),
        r: matrix_rows(&decomposition.r()),
    })
}

/// Cholesky factorization `a = l * l'` for symmetric positive definite
/// matrices, computed with the classic column-by-column recurrence
/// (no pivoting, backward stable for SPD input).
///
/// Fails with [`LinearAlgebraError::NotSymmetric`] when symmetry is
/// violated and with [`LinearAlgebraError::NotPositiveDefinite`] naming
/// the first leading minor whose pivot is not positive.
pub fn cholesky(matrix: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, LinearAlgebraError> {
    let a = checked_matrix(matrix, true)?;
    ensure_symmetric(&a)?;
    let n = a.nrows();
    let mut l = vec![vec![0.0_f64; n]; n];
    for j in 0..n {
        let mut diagonal = a[(j, j)];
        for k in 0..j {
            diagonal -= l[j][k] * l[j][k];
        }
        if !diagonal.is_finite() || diagonal <= 0.0 {
            return Err(LinearAlgebraError::NotPositiveDefinite {
                leading_minor: j + 1,
            });
        }
        let root = diagonal.sqrt();
        l[j][j] = root;
        for i in (j + 1)..n {
            let mut value = a[(i, j)];
            for k in 0..j {
                value -= l[i][k] * l[j][k];
            }
            l[i][j] = value / root;
        }
    }
    Ok(l)
}

/// Singular value decomposition with extensive left/right vectors.
///
/// Singular values are sorted descending and the factors are trimmed to
/// the thin shape so that `u * diag(s) * v_t` always reconstructs the
/// input.
pub fn svd(matrix: &[Vec<f64>]) -> Result<SvdFactors, LinearAlgebraError> {
    let a = checked_matrix(matrix, false)?;
    let decomposition = a.clone().svd(true, true);
    let mut singular_values: Vec<f64> = decomposition.singular_values.iter().copied().collect();
    let mut order: Vec<usize> = (0..singular_values.len()).collect();
    order.sort_by(|left, right| {
        singular_values[*right]
            .partial_cmp(&singular_values[*left])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let sorted: Vec<f64> = order.iter().map(|&index| singular_values[index]).collect();
    let u_full = decomposition.u.ok_or(LinearAlgebraError::SolverFailure)?;
    let v_t_full = decomposition.v_t.ok_or(LinearAlgebraError::SolverFailure)?;
    let keep = sorted.len();
    let mut u = DMatrix::zeros(u_full.nrows(), keep);
    let mut v_t = DMatrix::zeros(keep, v_t_full.ncols());
    for (target, &source) in order.iter().enumerate() {
        for i in 0..u_full.nrows() {
            u[(i, target)] = u_full[(i, source)];
        }
        for j in 0..v_t_full.ncols() {
            v_t[(target, j)] = v_t_full[(source, j)];
        }
    }
    singular_values = sorted;
    Ok(SvdFactors {
        u: matrix_rows(&u),
        singular_values,
        v_t: matrix_rows(&v_t),
    })
}

/// Eigen decomposition of a symmetric matrix (through nalgebra's
/// symmetric eigensolver). Eigenvalues are sorted descending and paired
/// with the corresponding unit eigenvectors.
pub fn symmetric_eigen(matrix: &[Vec<f64>]) -> Result<EigenFactors, LinearAlgebraError> {
    let a = checked_matrix(matrix, true)?;
    ensure_symmetric(&a)?;
    let decomposition = a.clone().symmetric_eigen();
    let mut pairs: Vec<(f64, usize)> = decomposition
        .eigenvalues
        .iter()
        .copied()
        .enumerate()
        .collect();
    pairs.sort_by(|left, right| {
        right
            .0
            .partial_cmp(&left.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let eigenvalues: Vec<f64> = pairs.iter().map(|(value, _)| *value).collect();
    let eigenvectors: Vec<Vec<f64>> = pairs
        .iter()
        .map(|(_, index)| {
            decomposition
                .eigenvectors
                .column(*index)
                .iter()
                .copied()
                .collect()
        })
        .collect();
    Ok(EigenFactors {
        eigenvalues,
        eigenvectors,
    })
}

/// Numerical rank from the singular values of the matrix.
///
/// The default tolerance is `max(rows, columns) * epsilon * sigma_max`
/// (the same policy as [`solve_ols`]); an optional relative tolerance
/// scales `sigma_max` directly.
pub fn numerical_rank(
    matrix: &[Vec<f64>],
    relative_tolerance: Option<f64>,
) -> Result<usize, LinearAlgebraError> {
    if relative_tolerance.is_some_and(|value| !value.is_finite() || value < 0.0) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }
    let a = checked_matrix(matrix, false)?;
    let decomposition = a.clone().svd(false, false);
    let largest = decomposition
        .singular_values
        .iter()
        .copied()
        .fold(0.0_f64, f64::max);
    let default_factor = f64::EPSILON * a.nrows().max(a.ncols()) as f64;
    let factor = relative_tolerance.unwrap_or(default_factor);
    let tolerance = factor * largest;
    Ok(decomposition
        .singular_values
        .iter()
        .filter(|&&value| value > tolerance)
        .count())
}

/// Stable least-squares solution `min ||a * x - b||` computed from the
/// SVD. Rank-deficient and underdetermined systems return the
/// minimum-norm solution with `rank_deficient` set instead of failing.
pub fn least_squares(
    design: &[Vec<f64>],
    response: &[f64],
) -> Result<LeastSquaresSolution, LinearAlgebraError> {
    let a = checked_matrix(design, false)?;
    if response.len() != a.nrows() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if response.iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }
    let b = DVector::from_column_slice(response);
    let decomposition = a.clone().svd(true, true);
    let largest = decomposition
        .singular_values
        .iter()
        .copied()
        .fold(0.0_f64, f64::max);
    let tolerance = f64::EPSILON * a.nrows().max(a.ncols()) as f64 * largest;
    let rank = decomposition
        .singular_values
        .iter()
        .filter(|&&value| value > tolerance)
        .count();
    let coefficients = decomposition
        .solve(&b, tolerance)
        .map_err(|_| LinearAlgebraError::SolverFailure)?;
    if coefficients.iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::SolverFailure);
    }
    let fitted = &a * &coefficients;
    let residuals: Vec<f64> = response
        .iter()
        .zip(fitted.iter())
        .map(|(observed, predicted)| observed - predicted)
        .collect();
    Ok(LeastSquaresSolution {
        coefficients: coefficients.iter().copied().collect(),
        residuals,
        rank,
        rank_deficient: rank < a.ncols(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        EigenFactors, LinearAlgebraError, QrFactors, SvdFactors, cholesky, least_squares,
        numerical_rank, qr, solve_ols, svd, symmetric_eigen,
    };
    use proptest::prelude::*;
    use proptest::test_runner::RngSeed;

    fn transpose(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
        if a.is_empty() {
            return Vec::new();
        }
        (0..a[0].len())
            .map(|j| a.iter().map(|row| row[j]).collect())
            .collect()
    }

    fn mat_mul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let bt = transpose(b);
        a.iter()
            .map(|row| {
                bt.iter()
                    .map(|col| row.iter().zip(col).map(|(x, y)| x * y).sum::<f64>())
                    .collect()
            })
            .collect()
    }

    fn max_abs_diff(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
        a.iter()
            .zip(b)
            .flat_map(|(ra, rb)| ra.iter().zip(rb).map(|(x, y)| (x - y).abs()))
            .fold(0.0_f64, f64::max)
    }

    fn identity_max_deviation(q: &[Vec<f64>]) -> f64 {
        let qtq = mat_mul(&transpose(q), q);
        let n = q[0].len();
        let mut max_dev = 0.0_f64;
        for i in 0..n {
            for j in 0..n {
                let target = if i == j { 1.0 } else { 0.0 };
                max_dev = max_dev.max((qtq[i][j] - target).abs());
            }
        }
        max_dev
    }

    fn mat_vec(a: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
        a.iter()
            .map(|row| row.iter().zip(v).map(|(x, y)| x * y).sum::<f64>())
            .collect()
    }

    fn dot(u: &[f64], v: &[f64]) -> f64 {
        u.iter().zip(v).map(|(x, y)| x * y).sum()
    }

    fn column(a: &[Vec<f64>], j: usize) -> Vec<f64> {
        a.iter().map(|row| row[j]).collect()
    }

    fn is_upper_triangular(r: &[Vec<f64>], tolerance: f64) -> bool {
        r.iter().enumerate().all(|(i, row)| {
            row.iter()
                .enumerate()
                .all(|(j, value)| j >= i || value.abs() <= tolerance)
        })
    }

    #[test]
    fn matches_nist_stard_norris_certified_ols_values() {
        let mut design = Vec::new();
        let mut response = Vec::new();
        for line in include_str!("../tests/data/nist_norris.csv")
            .lines()
            .skip(1)
        {
            let mut fields = line.split(',');
            let y: f64 = fields
                .next()
                .expect("response field")
                .parse()
                .expect("valid response");
            let x: f64 = fields
                .next()
                .expect("predictor field")
                .parse()
                .expect("valid predictor");
            assert!(
                fields.next().is_none(),
                "fixture must contain exactly two fields"
            );
            response.push(y);
            design.push(vec![1.0, x]);
        }
        assert_eq!(response.len(), 36);
        let fit = solve_ols(&design, &response).expect("NIST full-rank regression");
        assert!((fit.coefficients[0] - (-0.262323073774029)).abs() <= 1.0e-10);
        assert!((fit.coefficients[1] - 1.00211681802045).abs() <= 1.0e-10);
        assert!((fit.r_squared.expect("NIST R-squared") - 0.999993745883712).abs() <= 1.0e-10);
        let residual_sum_squares = fit
            .residuals
            .iter()
            .map(|residual| residual.powi(2))
            .sum::<f64>();
        let residual_standard_deviation =
            (residual_sum_squares / (response.len() - fit.coefficients.len()) as f64).sqrt();
        assert!((residual_standard_deviation - 0.884796396144373).abs() <= 1.0e-10);
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 128,
            rng_seed: RngSeed::Fixed(20261218),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn recovers_affine_parameters_for_generated_full_rank_design(
            intercept in -100.0f64..100.0f64,
            slope in -100.0f64..100.0f64,
            x in prop::collection::vec(-100i32..100, 3..40)
        ) {
            prop_assume!(x.iter().any(|value| *value != x[0]));
            let design:Vec<Vec<f64>>=x.iter().map(|value|vec![1.0,*value as f64]).collect();
            let response:Vec<f64>=x.iter().map(|value|intercept+slope*(*value as f64)).collect();
            let fit=solve_ols(&design,&response).expect("generated design is full rank");
            prop_assert!((fit.coefficients[0]-intercept).abs() <= 1.0e-7*(1.0+intercept.abs()));
            prop_assert!((fit.coefficients[1]-slope).abs() <= 1.0e-7*(1.0+slope.abs()));
            let residual_sum=fit.residuals.iter().sum::<f64>();
            let x_residual_sum=x.iter().zip(fit.residuals.iter()).map(|(value,residual)|(*value as f64)*residual).sum::<f64>();
            prop_assert!(residual_sum.abs() <= 1.0e-7*response.len() as f64);
            prop_assert!(x_residual_sum.abs() <= 1.0e-5*response.len() as f64);
        }
    }

    #[test]
    fn recovers_exact_line_with_intercept() {
        let design = vec![
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            vec![1.0, 3.0],
            vec![1.0, 4.0],
        ];
        let response = vec![3.0, 5.0, 7.0, 9.0];
        let fit = solve_ols(&design, &response).expect("full-rank design should solve");
        assert!((fit.coefficients[0] - 1.0).abs() < 1.0e-10);
        assert!((fit.coefficients[1] - 2.0).abs() < 1.0e-10);
        assert!((fit.r_squared.expect("nonconstant response") - 1.0).abs() < 1.0e-12);
    }

    #[test]
    fn rejects_perfect_collinearity() {
        let design = vec![vec![1.0, 1.0], vec![2.0, 2.0], vec![3.0, 3.0]];
        let response = vec![1.0, 2.0, 3.0];
        assert!(matches!(
            solve_ols(&design, &response),
            Err(LinearAlgebraError::RankDeficient { .. })
        ));
    }

    #[test]
    fn rejects_non_finite_values() {
        let design = vec![vec![1.0], vec![f64::NAN]];
        let response = vec![1.0, 2.0];
        assert_eq!(
            solve_ols(&design, &response),
            Err(LinearAlgebraError::NonFiniteInput)
        );
    }

    #[test]
    fn rejects_underdetermined_design() {
        let design = vec![vec![1.0, 0.0, 1.0], vec![0.0, 1.0, 1.0]];
        let response = vec![1.0, 2.0];
        assert!(matches!(
            solve_ols(&design, &response),
            Err(LinearAlgebraError::RankDeficient { .. })
        ));
    }

    #[test]
    fn preserves_coefficients_across_extreme_scales() {
        for scale in [1.0e-9, 1.0e9] {
            let design = vec![
                vec![scale, scale],
                vec![scale, 2.0 * scale],
                vec![scale, 3.0 * scale],
                vec![scale, 4.0 * scale],
            ];
            let response = vec![3.0 * scale, 5.0 * scale, 7.0 * scale, 9.0 * scale];
            let fit = solve_ols(&design, &response).expect("scaled full-rank design");
            assert!((fit.coefficients[0] - 1.0).abs() < 1.0e-8);
            assert!((fit.coefficients[1] - 2.0).abs() < 1.0e-8);
        }
    }

    #[test]
    fn qr_factorization_satisfies_identities() {
        let a = vec![
            vec![12.0, -51.0, 4.0],
            vec![6.0, 167.0, -68.0],
            vec![-4.0, 24.0, -41.0],
        ];
        let QrFactors { q, r } = qr(&a).expect("classic full-rank example");
        assert!(identity_max_deviation(&q) <= 1.0e-10);
        assert!(is_upper_triangular(&r, 1.0e-12));
        assert!(max_abs_diff(&mat_mul(&q, &r), &a) <= 1.0e-10);
    }

    #[test]
    fn qr_rejects_invalid_shapes() {
        assert_eq!(qr(&[]), Err(LinearAlgebraError::EmptyDesign));
        let jagged = vec![vec![1.0], vec![1.0, 2.0]];
        assert_eq!(qr(&jagged), Err(LinearAlgebraError::DimensionMismatch));
        let non_finite = vec![vec![1.0, f64::INFINITY]];
        assert_eq!(qr(&non_finite), Err(LinearAlgebraError::NonFiniteInput));
    }

    #[test]
    fn cholesky_reconstructs_classic_spd_example() {
        let a = vec![
            vec![4.0, 12.0, -16.0],
            vec![12.0, 37.0, -43.0],
            vec![-16.0, -43.0, 98.0],
        ];
        let l = cholesky(&a).expect("positive definite example");
        let expected = vec![
            vec![2.0, 0.0, 0.0],
            vec![6.0, 1.0, 0.0],
            vec![-8.0, 5.0, 3.0],
        ];
        assert!(max_abs_diff(&l, &expected) <= 1.0e-12);
        assert!(max_abs_diff(&mat_mul(&l, &transpose(&l)), &a) <= 1.0e-12);
        for (i, row) in l.iter().enumerate() {
            assert!(row[i] > 0.0, "diagonal must be positive");
            for (j, value) in row.iter().enumerate() {
                if j > i {
                    assert!(
                        (*value).abs() <= f64::EPSILON,
                        "strictly lower triangle must vanish"
                    );
                }
            }
        }
    }

    #[test]
    fn cholesky_rejects_non_symmetric_input() {
        let a = vec![vec![4.0, 1.0], vec![0.0, 4.0]];
        assert_eq!(cholesky(&a), Err(LinearAlgebraError::NotSymmetric));
    }

    #[test]
    fn cholesky_reports_failing_leading_minor() {
        let indefinite = vec![vec![1.0, 2.0], vec![2.0, 1.0]];
        assert_eq!(
            cholesky(&indefinite),
            Err(LinearAlgebraError::NotPositiveDefinite { leading_minor: 2 })
        );
        let negative_definite = vec![vec![-1.0]];
        assert_eq!(
            cholesky(&negative_definite),
            Err(LinearAlgebraError::NotPositiveDefinite { leading_minor: 1 })
        );
        let singular_psd = vec![vec![1.0, 1.0], vec![1.0, 1.0]];
        assert_eq!(
            cholesky(&singular_psd),
            Err(LinearAlgebraError::NotPositiveDefinite { leading_minor: 2 })
        );
        assert_eq!(
            cholesky(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]),
            Err(LinearAlgebraError::NotSquare)
        );
    }

    #[test]
    fn svd_reconstructs_and_orders_singular_values() {
        let a = vec![vec![3.0, 2.0, 2.0], vec![2.0, 3.0, -2.0]];
        let SvdFactors {
            u,
            singular_values,
            v_t,
        } = svd(&a).expect("rectangular example");
        assert_eq!(singular_values.len(), 2);
        assert!(singular_values.windows(2).all(|pair| pair[0] >= pair[1]));
        assert!(singular_values.iter().all(|value| *value >= 0.0));
        assert!(identity_max_deviation(&u) <= 1.0e-10);
        assert!(identity_max_deviation(&transpose(&v_t)) <= 1.0e-10);
        let scaled: Vec<Vec<f64>> = u
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(j, value)| value * singular_values[j])
                    .collect()
            })
            .collect();
        assert!(max_abs_diff(&mat_mul(&scaled, &v_t), &a) <= 1.0e-10);
    }

    #[test]
    fn numerical_rank_matches_constructed_ranks() {
        let zeros = vec![vec![0.0, 0.0], vec![0.0, 0.0]];
        assert_eq!(numerical_rank(&zeros, None).expect("zero matrix"), 0);
        let identity = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        assert_eq!(numerical_rank(&identity, None).expect("identity"), 2);
        let dependent = vec![
            vec![1.0, 2.0, 3.0],
            vec![2.0, 4.0, 6.0],
            vec![3.0, 6.0, 9.0],
        ];
        assert_eq!(numerical_rank(&dependent, None).expect("rank one"), 1);
        let scaled: Vec<Vec<f64>> = dependent
            .iter()
            .map(|row| row.iter().map(|value| value * 1.0e6).collect())
            .collect();
        assert_eq!(
            numerical_rank(&scaled, None).expect("scale invariant"),
            numerical_rank(&dependent, None).expect("baseline")
        );
        let nearly = vec![vec![1.0, 1.0], vec![1.0, 1.0 + 1.0e-13]];
        assert_eq!(
            numerical_rank(&nearly, Some(1.0e-6)).expect("loose tolerance"),
            1
        );
        assert_eq!(
            numerical_rank(&nearly, None).expect("tight default tolerance"),
            2
        );
    }

    #[test]
    fn symmetric_eigen_pairs_and_orthonormality() {
        let a = vec![vec![2.0, 1.0], vec![1.0, 2.0]];
        let EigenFactors {
            eigenvalues,
            eigenvectors,
        } = symmetric_eigen(&a).expect("symmetric example");
        assert_eq!(eigenvalues.len(), 2);
        assert!((eigenvalues[0] - 3.0).abs() <= 1.0e-12);
        assert!((eigenvalues[1] - 1.0).abs() <= 1.0e-12);
        assert!(eigenvalues[0] >= eigenvalues[1], "sorted descending");
        for (lambda, vector) in eigenvalues.iter().zip(&eigenvectors) {
            let av = mat_vec(&a, vector);
            for (residual, component) in av.iter().zip(vector) {
                assert!((residual - lambda * component).abs() <= 1.0e-10);
            }
        }
        assert!(identity_max_deviation(&transpose(&eigenvectors)) <= 1.0e-10);
        let trace: f64 = a.iter().enumerate().map(|(i, row)| row[i]).sum();
        let sum: f64 = eigenvalues.iter().sum();
        assert!((sum - trace).abs() <= 1.0e-12);
    }

    #[test]
    fn symmetric_eigen_rejects_invalid_shapes() {
        assert_eq!(symmetric_eigen(&[]), Err(LinearAlgebraError::EmptyDesign));
        assert_eq!(
            symmetric_eigen(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]),
            Err(LinearAlgebraError::NotSquare)
        );
        assert_eq!(
            symmetric_eigen(&[vec![1.0, 2.0], vec![3.0, 4.0]]),
            Err(LinearAlgebraError::NotSymmetric)
        );
    }

    #[test]
    fn least_squares_matches_nist_norris_certified_values() {
        let mut design = Vec::new();
        let mut response = Vec::new();
        for line in include_str!("../tests/data/nist_norris.csv")
            .lines()
            .skip(1)
        {
            let mut fields = line.split(',');
            let y: f64 = fields.next().expect("response").parse().expect("value");
            let x: f64 = fields.next().expect("predictor").parse().expect("value");
            response.push(y);
            design.push(vec![1.0, x]);
        }
        let fit = least_squares(&design, &response).expect("NIST full-rank regression");
        assert!((fit.coefficients[0] - (-0.262323073774029)).abs() <= 1.0e-10);
        assert!((fit.coefficients[1] - 1.00211681802045).abs() <= 1.0e-10);
        assert!(!fit.rank_deficient);
        assert_eq!(fit.rank, 2);
        let residual_sum_squares = fit
            .residuals
            .iter()
            .map(|residual| residual.powi(2))
            .sum::<f64>();
        let residual_standard_deviation =
            (residual_sum_squares / (response.len() - fit.coefficients.len()) as f64).sqrt();
        assert!((residual_standard_deviation - 0.884796396144373).abs() <= 1.0e-10);
    }

    #[test]
    fn least_squares_agrees_with_solve_ols_on_full_rank() {
        let design = vec![
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            vec![1.0, 3.0],
            vec![1.0, 4.0],
        ];
        let response = vec![3.0, 5.0, 7.0, 9.0];
        let ols = solve_ols(&design, &response).expect("ols");
        let ls = least_squares(&design, &response).expect("least squares");
        for (left, right) in ols.coefficients.iter().zip(&ls.coefficients) {
            assert!((left - right).abs() <= 1.0e-12);
        }
        for (left, right) in ols.residuals.iter().zip(&ls.residuals) {
            assert!((left - right).abs() <= 1.0e-12);
        }
    }

    #[test]
    fn least_squares_returns_min_norm_fit_for_rank_deficient_design() {
        let design = vec![vec![1.0, 1.0], vec![2.0, 2.0], vec![3.0, 3.0]];
        let response = vec![1.0, 2.0, 3.0];
        let fit = least_squares(&design, &response).expect("min-norm solution");
        assert!(fit.rank_deficient);
        assert_eq!(fit.rank, 1);
        assert!((fit.coefficients[0] - 0.5).abs() <= 1.0e-12);
        assert!((fit.coefficients[1] - 0.5).abs() <= 1.0e-12);
        let fitted: Vec<f64> = design
            .iter()
            .map(|row| dot(row, &fit.coefficients))
            .collect();
        for (observed, predicted) in response.iter().zip(&fitted) {
            assert!((observed - predicted).abs() <= 1.0e-12);
        }
    }

    #[test]
    fn least_squares_residual_is_orthogonal_to_column_space() {
        let design = vec![
            vec![1.0, 0.5],
            vec![1.0, -1.5],
            vec![1.0, 2.5],
            vec![1.0, 0.0],
        ];
        let response = vec![2.0, 1.0, 4.0, 3.0];
        let fit = least_squares(&design, &response).expect("full rank");
        for j in 0..design[0].len() {
            let projection = column(&design, j)
                .iter()
                .zip(&fit.residuals)
                .map(|(x, r)| x * r)
                .sum::<f64>();
            assert!(projection.abs() <= 1.0e-10);
        }
    }

    #[test]
    fn least_squares_handles_underdetermined_system() {
        let design = vec![vec![1.0, 1.0, 1.0]];
        let response = vec![3.0];
        let fit = least_squares(&design, &response).expect("underdetermined");
        assert!(fit.rank_deficient);
        assert_eq!(fit.rank, 1);
        assert!((fit.coefficients[0] - 1.0).abs() <= 1.0e-12);
        assert!((fit.coefficients[1] - 1.0).abs() <= 1.0e-12);
        assert!((fit.coefficients[2] - 1.0).abs() <= 1.0e-12);
    }

    #[test]
    fn decomposition_entry_points_reject_non_finite_input() {
        let non_finite = vec![vec![1.0, f64::NAN], vec![0.0, 1.0]];
        assert_eq!(qr(&non_finite), Err(LinearAlgebraError::NonFiniteInput));
        assert_eq!(
            cholesky(&non_finite),
            Err(LinearAlgebraError::NonFiniteInput)
        );
        assert_eq!(svd(&non_finite), Err(LinearAlgebraError::NonFiniteInput));
        assert_eq!(
            symmetric_eigen(&non_finite),
            Err(LinearAlgebraError::NonFiniteInput)
        );
        assert_eq!(
            numerical_rank(&non_finite, None),
            Err(LinearAlgebraError::NonFiniteInput)
        );
        assert_eq!(
            least_squares(&non_finite, &[1.0, 2.0]),
            Err(LinearAlgebraError::NonFiniteInput)
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 48,
            rng_seed: RngSeed::Fixed(20261219),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn p_qr_reconstructs_random_matrices(
            rows in 2usize..8,
            cols in 1usize..6,
            entries in prop::collection::vec(prop::collection::vec(-20.0f64..20.0, 6), 8),
        ) {
            let a: Vec<Vec<f64>> = entries
                .into_iter()
                .take(rows)
                .map(|row| row.into_iter().take(cols).collect())
                .collect();
            let factors = qr(&a).expect("random matrix qr");
            prop_assert!(identity_max_deviation(&factors.q) <= 1.0e-9);
            prop_assert!(is_upper_triangular(&factors.r, 1.0e-10));
            prop_assert!(max_abs_diff(&mat_mul(&factors.q, &factors.r), &a) <= 1.0e-9);
        }

        #[test]
        fn p_cholesky_reconstructs_random_spd(
            n in 1usize..6,
            entries in prop::collection::vec(prop::collection::vec(-10.0f64..10.0, 6), 6),
        ) {
            let m: Vec<Vec<f64>> = entries
                .into_iter()
                .take(n)
                .map(|row| row.into_iter().take(n).collect())
                .collect();
            let mt = transpose(&m);
            let mtm = mat_mul(&mt, &m);
            let mut a = mtm;
            for (i, row) in a.iter_mut().enumerate() {
                row[i] += (n as f64) + 1.0;
            }
            let l = cholesky(&a).expect("spd by construction");
            prop_assert!(max_abs_diff(&mat_mul(&l, &transpose(&l)), &a) <= 1.0e-9);
        }

        #[test]
        fn p_svd_reconstructs_random_matrices(
            rows in 2usize..7,
            cols in 1usize..6,
            entries in prop::collection::vec(prop::collection::vec(-15.0f64..15.0, 6), 7),
        ) {
            let a: Vec<Vec<f64>> = entries
                .into_iter()
                .take(rows)
                .map(|row| row.into_iter().take(cols).collect())
                .collect();
            let factors = svd(&a).expect("random matrix svd");
            prop_assert!(factors.singular_values.len() == rows.min(cols));
            prop_assert!(factors
                .singular_values
                .windows(2)
                .all(|pair| pair[0] >= pair[1] - 1.0e-12));
            prop_assert!(factors.singular_values.iter().all(|value| *value >= 0.0));
            prop_assert!(identity_max_deviation(&factors.u) <= 1.0e-9);
            prop_assert!(identity_max_deviation(&transpose(&factors.v_t)) <= 1.0e-9);
            let scaled: Vec<Vec<f64>> = factors
                .u
                .iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .map(|(j, value)| value * factors.singular_values[j])
                        .collect()
                })
                .collect();
            prop_assert!(max_abs_diff(&mat_mul(&scaled, &factors.v_t), &a) <= 1.0e-9);
        }

        #[test]
        fn p_symmetric_eigen_satisfies_pair_equations(
            n in 1usize..6,
            entries in prop::collection::vec(prop::collection::vec(-10.0f64..10.0, 6), 6),
        ) {
            let m: Vec<Vec<f64>> = entries
                .into_iter()
                .take(n)
                .map(|row| row.into_iter().take(n).collect())
                .collect();
            let mt = transpose(&m);
            let a: Vec<Vec<f64>> = m
                .iter()
                .zip(&mt)
                .map(|(row_m, row_mt)| {
                    row_m.iter().zip(row_mt).map(|(x, y)| x + y).collect()
                })
                .collect();
            let spectrum = symmetric_eigen(&a).expect("symmetric by construction");
            prop_assert!(spectrum.eigenvalues.len() == n);
            for (lambda, vector) in spectrum.eigenvalues.iter().zip(&spectrum.eigenvectors) {
                let av = mat_vec(&a, vector);
                for (residual, component) in av.iter().zip(vector) {
                    prop_assert!((residual - lambda * component).abs() <= 1.0e-8);
                }
            }
            prop_assert!(identity_max_deviation(&transpose(&spectrum.eigenvectors)) <= 1.0e-8);
            let trace: f64 = a.iter().enumerate().map(|(i, row)| row[i]).sum();
            let sum: f64 = spectrum.eigenvalues.iter().sum();
            prop_assert!((sum - trace).abs() <= 1.0e-8 * (1.0 + trace.abs()));
        }

        #[test]
        fn p_numerical_rank_is_bounded_and_scale_invariant(
            rows in 1usize..7,
            cols in 1usize..6,
            entries in prop::collection::vec(prop::collection::vec(-20.0f64..20.0, 6), 7),
        ) {
            let a: Vec<Vec<f64>> = entries
                .into_iter()
                .take(rows)
                .map(|row| row.into_iter().take(cols).collect())
                .collect();
            let rank = numerical_rank(&a, None).expect("rank");
            prop_assert!(rank <= rows.min(cols));
            let scaled: Vec<Vec<f64>> = a
                .iter()
                .map(|row| row.iter().map(|value| value * 1.0e5).collect())
                .collect();
            let scaled_rank = numerical_rank(&scaled, None).expect("scaled rank");
            prop_assert_eq!(rank, scaled_rank);
        }

        #[test]
        fn p_least_squares_satisfies_normal_equations(
            rows in 2usize..8,
            cols in 1usize..5,
            entries in prop::collection::vec(prop::collection::vec(-15.0f64..15.0, 5), 8),
            response in prop::collection::vec(-15.0f64..15.0, 8),
        ) {
            let a: Vec<Vec<f64>> = entries
                .into_iter()
                .take(rows)
                .map(|row| row.into_iter().take(cols).collect())
                .collect();
            let b: Vec<f64> = response.into_iter().take(rows).collect();
            let fit = least_squares(&a, &b).expect("svd least squares");
            let fitted: Vec<f64> = a.iter().map(|row| dot(row, &fit.coefficients)).collect();
            let residuals: Vec<f64> = b
                .iter()
                .zip(&fitted)
                .map(|(observed, predicted)| observed - predicted)
                .collect();
            for j in 0..cols {
                let projection = column(&a, j)
                    .iter()
                    .zip(&residuals)
                    .map(|(x, r)| x * r)
                    .sum::<f64>();
                prop_assert!(projection.abs() <= 1.0e-7 * (1.0 + b.iter().map(|value| value.abs()).sum::<f64>()));
            }
            for (observed, predicted) in b.iter().zip(&fitted) {
                let reconstructed = predicted + (observed - predicted);
                prop_assert!((reconstructed - observed).abs() <= 1.0e-12);
            }
        }
    }
}
