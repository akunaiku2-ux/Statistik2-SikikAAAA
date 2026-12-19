//! Typed in-memory numeric datasets with revisioned undo/redo history.
//!
//! File-format adapters are intentionally separate from this core model.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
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
    #[serde(skip)]
    undo_stack: Vec<Vec<NumericColumn>>,
    #[serde(skip)]
    redo_stack: Vec<Vec<NumericColumn>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DatasetError {
    EmptyId,
    EmptyName,
    NoColumns,
    EmptyColumnName,
    UnequalColumnLengths,
    NonFiniteValue,
    DuplicateColumnName(String),
    ColumnNotFound(String),
    RowOutOfBounds(usize),
    RevisionOverflow,
    LastColumn,
    NoUndo,
    NoRedo,
}

impl fmt::Display for DatasetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => write!(f, "dataset id must not be empty"),
            Self::EmptyName => write!(f, "dataset name must not be empty"),
            Self::NoColumns => write!(f, "dataset must contain at least one column"),
            Self::EmptyColumnName => write!(f, "column name must not be empty"),
            Self::UnequalColumnLengths => {
                write!(f, "all dataset columns must have the same row count")
            }
            Self::NonFiniteValue => {
                write!(f, "dataset cells must be finite numbers or missing values")
            }
            Self::DuplicateColumnName(name) => write!(f, "duplicate column name: {name}"),
            Self::ColumnNotFound(name) => write!(f, "column not found: {name}"),
            Self::RowOutOfBounds(row) => write!(f, "row index out of bounds: {row}"),
            Self::RevisionOverflow => write!(f, "dataset revision counter overflow"),
            Self::LastColumn => write!(f, "a dataset must retain at least one column"),
            Self::NoUndo => write!(f, "there is no dataset operation to undo"),
            Self::NoRedo => write!(f, "there is no dataset operation to redo"),
        }
    }
}

impl std::error::Error for DatasetError {}

impl Dataset {
    pub fn new(
        id: String,
        name: String,
        columns: Vec<NumericColumn>,
    ) -> Result<Self, DatasetError> {
        if id.trim().is_empty() {
            return Err(DatasetError::EmptyId);
        }
        if name.trim().is_empty() {
            return Err(DatasetError::EmptyName);
        }
        Self::validate_columns(&columns)?;
        Ok(Self {
            id,
            name,
            columns,
            revision: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        })
    }

    fn validate_columns(columns: &[NumericColumn]) -> Result<(), DatasetError> {
        if columns.is_empty() {
            return Err(DatasetError::NoColumns);
        }
        let expected_rows = columns[0].values.len();
        if columns
            .iter()
            .any(|column| column.values.len() != expected_rows)
        {
            return Err(DatasetError::UnequalColumnLengths);
        }
        let mut names = HashSet::new();
        for column in columns {
            if column.name.trim().is_empty() {
                return Err(DatasetError::EmptyColumnName);
            }
            if column
                .values
                .iter()
                .flatten()
                .any(|value| !value.is_finite())
            {
                return Err(DatasetError::NonFiniteValue);
            }
            if !names.insert(column.name.as_str()) {
                return Err(DatasetError::DuplicateColumnName(column.name.clone()));
            }
        }
        Ok(())
    }

    fn commit_columns(&mut self, next: Vec<NumericColumn>) -> Result<(), DatasetError> {
        Self::validate_columns(&next)?;
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(DatasetError::RevisionOverflow)?;
        self.undo_stack.push(self.columns.clone());
        self.redo_stack.clear();
        self.columns = next;
        self.revision = next_revision;
        Ok(())
    }

    pub fn row_count(&self) -> usize {
        self.columns.first().map_or(0, |column| column.values.len())
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.name == name)
    }

    pub fn rename_column(&mut self, index: usize, new_name: String) -> Result<(), DatasetError> {
        if new_name.trim().is_empty() {
            return Err(DatasetError::EmptyColumnName);
        }
        if index >= self.columns.len() {
            return Err(DatasetError::ColumnNotFound(index.to_string()));
        }
        let mut next = self.columns.clone();
        next[index].name = new_name;
        self.commit_columns(next)
    }

    pub fn drop_column(&mut self, index: usize) -> Result<(), DatasetError> {
        if index >= self.columns.len() {
            return Err(DatasetError::ColumnNotFound(index.to_string()));
        }
        if self.columns.len() == 1 {
            return Err(DatasetError::LastColumn);
        }
        let mut next = self.columns.clone();
        next.remove(index);
        self.commit_columns(next)
    }

    pub fn edit_cell(
        &mut self,
        column: usize,
        row: usize,
        value: Option<f64>,
    ) -> Result<(), DatasetError> {
        if column >= self.columns.len() {
            return Err(DatasetError::ColumnNotFound(column.to_string()));
        }
        if row >= self.row_count() {
            return Err(DatasetError::RowOutOfBounds(row));
        }
        if value.is_some_and(|number| !number.is_finite()) {
            return Err(DatasetError::NonFiniteValue);
        }
        let mut next = self.columns.clone();
        next[column].values[row] = value;
        self.commit_columns(next)
    }

    pub fn undo(&mut self) -> Result<(), DatasetError> {
        if self.undo_stack.is_empty() {
            return Err(DatasetError::NoUndo);
        }
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(DatasetError::RevisionOverflow)?;
        let previous = self.undo_stack.pop().ok_or(DatasetError::NoUndo)?;
        self.redo_stack.push(self.columns.clone());
        self.columns = previous;
        self.revision = next_revision;
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), DatasetError> {
        if self.redo_stack.is_empty() {
            return Err(DatasetError::NoRedo);
        }
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(DatasetError::RevisionOverflow)?;
        let next = self.redo_stack.pop().ok_or(DatasetError::NoRedo)?;
        self.undo_stack.push(self.columns.clone());
        self.columns = next;
        self.revision = next_revision;
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{Dataset, DatasetError, NumericColumn};

    fn sample() -> Dataset {
        Dataset::new(
            "d1".into(),
            "sample".into(),
            vec![
                NumericColumn {
                    name: "x".into(),
                    values: vec![Some(1.0), Some(2.0)],
                },
                NumericColumn {
                    name: "y".into(),
                    values: vec![Some(3.0), None],
                },
            ],
        )
        .expect("valid dataset")
    }

    #[test]
    fn enforces_rectangular_data() {
        let columns = vec![
            NumericColumn {
                name: "x".into(),
                values: vec![Some(1.0), Some(2.0)],
            },
            NumericColumn {
                name: "y".into(),
                values: vec![Some(3.0)],
            },
        ];
        assert_eq!(
            Dataset::new("d1".into(), "sample".into(), columns),
            Err(DatasetError::UnequalColumnLengths)
        );
    }

    #[test]
    fn locates_columns_by_name() {
        let dataset = sample();
        assert_eq!(dataset.column_index("x"), Some(0));
        assert_eq!(dataset.row_count(), 2);
    }

    #[test]
    fn undo_redo_increments_revision_monotonically() {
        let mut dataset = sample();
        dataset
            .rename_column(0, "predictor".into())
            .expect("rename");
        assert_eq!(dataset.revision, 1);
        assert!(dataset.can_undo());
        dataset.undo().expect("undo");
        assert_eq!(dataset.revision, 2);
        assert_eq!(dataset.columns[0].name, "x");
        dataset.redo().expect("redo");
        assert_eq!(dataset.revision, 3);
        assert_eq!(dataset.columns[0].name, "predictor");
    }

    #[test]
    fn refuses_to_drop_last_column() {
        let mut dataset = Dataset::new(
            "d2".into(),
            "single".into(),
            vec![NumericColumn {
                name: "x".into(),
                values: vec![Some(1.0)],
            }],
        )
        .expect("valid");
        assert_eq!(dataset.drop_column(0), Err(DatasetError::LastColumn));
    }

    #[test]
    fn rejects_non_finite_values_at_dataset_creation() {
        let columns = vec![NumericColumn {
            name: "x".into(),
            values: vec![Some(f64::INFINITY)],
        }];
        assert_eq!(
            Dataset::new("d3".into(), "invalid".into(), columns),
            Err(DatasetError::NonFiniteValue)
        );
    }

    #[test]
    fn rejects_non_finite_cell_edits() {
        let mut dataset = sample();
        assert_eq!(
            dataset.edit_cell(0, 0, Some(f64::NAN)),
            Err(DatasetError::NonFiniteValue)
        );
        assert_eq!(dataset.revision, 0);
    }
}
