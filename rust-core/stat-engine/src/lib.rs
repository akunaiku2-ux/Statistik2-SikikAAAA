//! Statistical procedures and method catalogue.

use serde::Serialize;
use stat_data::NumericColumn;
use stat_linalg::{LinearAlgebraError, OlsSolution, solve_ols};
use std::fmt;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct DescriptiveSummary {
    pub n: usize,
    pub missing: usize,
    pub mean: f64,
    pub standard_deviation: Option<f64>,
    pub standard_error: Option<f64>,
    pub median: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
    pub skewness: Option<f64>,
    pub excess_kurtosis: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    NoValidObservations,
    LinearAlgebra(LinearAlgebraError),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoValidObservations => write!(f, "no finite observations are available"),
            Self::LinearAlgebra(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<LinearAlgebraError> for EngineError {
    fn from(value: LinearAlgebraError) -> Self {
        Self::LinearAlgebra(value)
    }
}

fn quantile(sorted: &[f64], probability: f64) -> f64 {
    let position = (sorted.len() - 1) as f64 * probability;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let weight = position - lower as f64;
    sorted[lower] * (1.0 - weight) + sorted[upper] * weight
}

/// Summarize finite observations; null and non-finite values count as missing.
/// Quantiles use the linear interpolation convention (R type 7).
pub fn descriptive_summary(column: &NumericColumn) -> Result<DescriptiveSummary, EngineError> {
    let values: Vec<f64> = column
        .values
        .iter()
        .flatten()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    let missing = column.values.len() - values.len();
    if values.is_empty() {
        return Err(EngineError::NoValidObservations);
    }

    let n = values.len();
    let mean = values.iter().sum::<f64>() / n as f64;
    let centered: Vec<f64> = values.iter().map(|value| value - mean).collect();
    let m2 = centered.iter().map(|value| value.powi(2)).sum::<f64>() / n as f64;
    let m3 = centered.iter().map(|value| value.powi(3)).sum::<f64>() / n as f64;
    let m4 = centered.iter().map(|value| value.powi(4)).sum::<f64>() / n as f64;
    let mut sorted = values;
    sorted.sort_by(f64::total_cmp);
    let median = quantile(&sorted, 0.5);
    let q1 = quantile(&sorted, 0.25);
    let q3 = quantile(&sorted, 0.75);
    let standard_deviation = if n > 1 {
        Some((m2 * n as f64 / (n - 1) as f64).sqrt())
    } else {
        None
    };
    let standard_error = standard_deviation.map(|sd| sd / (n as f64).sqrt());
    let skewness = if n >= 3 && m2 > 0.0 {
        Some(m3 / m2.powf(1.5))
    } else {
        None
    };
    let excess_kurtosis = if n >= 4 && m2 > 0.0 {
        Some(m4 / m2.powi(2) - 3.0)
    } else {
        None
    };

    Ok(DescriptiveSummary {
        n,
        missing,
        mean,
        standard_deviation,
        standard_error,
        median,
        q1,
        q3,
        iqr: q3 - q1,
        skewness,
        excess_kurtosis,
    })
}

pub fn ordinary_least_squares(
    design: &[Vec<f64>],
    response: &[f64],
) -> Result<OlsSolution, EngineError> {
    Ok(solve_ols(design, response)?)
}

#[cfg(test)]
mod tests {
    use super::{descriptive_summary, ordinary_least_squares};
    use stat_data::NumericColumn;

    #[test]
    fn computes_descriptive_statistics_with_missing_values() {
        let column = NumericColumn {
            name: "x".into(),
            values: vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), None],
        };
        let summary = descriptive_summary(&column).expect("four valid observations");
        assert_eq!(summary.n, 4);
        assert_eq!(summary.missing, 1);
        assert!((summary.mean - 2.5).abs() < 1.0e-12);
        assert!((summary.median - 2.5).abs() < 1.0e-12);
        assert!((summary.iqr - 1.5).abs() < 1.0e-12);
    }

    #[test]
    fn computes_ols_through_the_engine_layer() {
        let fit = ordinary_least_squares(
            &[vec![1.0, 1.0], vec![1.0, 2.0], vec![1.0, 3.0]],
            &[3.0, 5.0, 7.0],
        )
        .expect("full-rank design");
        assert!((fit.coefficients[1] - 2.0).abs() < 1.0e-10);
    }
}
