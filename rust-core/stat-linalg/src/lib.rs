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
) -> Result<DMatrix, LinearAlgebraError> {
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

fn ensure_symmetric(matrix: &DMatrix) -> Result<(), LinearAlgebraError> {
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

fn matrix_rows(matrix: &DMatrix) -> Vec<Vec<f64>> {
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
