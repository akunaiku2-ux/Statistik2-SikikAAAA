//! Numerical linear algebra primitives for StatForge.
//!
//! The first production routine is a rank-checked least-squares solver. The
//! API accepts an explicit design matrix; callers decide whether it includes
//! an intercept column.

use nalgebra::{DMatrix, DVector};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum LinearAlgebraError {
    EmptyDesign,
    DimensionMismatch,
    NonFiniteInput,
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

#[cfg(test)]
mod tests {
    use super::{LinearAlgebraError, solve_ols};
    use proptest::prelude::*;
    use proptest::test_runner::RngSeed;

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
}
