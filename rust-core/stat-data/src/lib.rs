//! Typed in-memory dataset primitives. File-format adapters are added in C2.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NumericColumn {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub columns: Vec<NumericColumn>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DatasetError {
    EmptyId,
    EmptyName,
    NoColumns,
    UnequalColumnLengths,
    DuplicateColumnName(String),
}

impl fmt::Display for DatasetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => write!(f, "dataset id must not be empty"),
            Self::EmptyName => write!(f, "dataset name must not be empty"),
            Self::NoColumns => write!(f, "dataset must contain at least one column"),
            Self::UnequalColumnLengths => write!(f, "all dataset columns must have the same row count"),
            Self::DuplicateColumnName(name) => write!(f, "duplicate column name: {name}"),
        }
    }
}

impl std::error::Error for DatasetError {}

impl Dataset {
    pub fn new(id: String, name: String, columns: Vec<NumericColumn>) -> Result<Self, DatasetError> {
        if id.trim().is_empty() {
            return Err(DatasetError::EmptyId);
        }
        if name.trim().is_empty() {
            return Err(DatasetError::EmptyName);
        }
        if columns.is_empty() {
            return Err(DatasetError::NoColumns);
        }
        let expected_rows = columns[0].values.len();
        if columns.iter().any(|column| column.values.len() != expected_rows) {
            return Err(DatasetError::UnequalColumnLengths);
        }
        let mut names = std::collections::HashSet::new();
        for column in &columns {
            if !names.insert(column.name.as_str()) {
                return Err(DatasetError::DuplicateColumnName(column.name.clone()));
            }
        }
        Ok(Self { id, name, columns, revision: 0 })
    }

    pub fn row_count(&self) -> usize {
        self.columns.first().map_or(0, |column| column.values.len())
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::{Dataset, DatasetError, NumericColumn};

    #[test]
    fn enforces_rectangular_data() {
        let columns = vec![
            NumericColumn { name: "x".into(), values: vec![Some(1.0), Some(2.0)] },
            NumericColumn { name: "y".into(), values: vec![Some(3.0)] },
        ];
        assert_eq!(
            Dataset::new("d1".into(), "sample".into(), columns),
            Err(DatasetError::UnequalColumnLengths)
        );
    }

    #[test]
    fn locates_columns_by_name() {
        let dataset = Dataset::new(
            "d1".into(),
            "sample".into(),
            vec![NumericColumn { name: "x".into(), values: vec![Some(1.0)] }],
        ).expect("valid dataset");
        assert_eq!(dataset.column_index("x"), Some(0));
        assert_eq!(dataset.row_count(), 1);
    }
}
