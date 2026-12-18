//! Shared script-language identifiers and diagnostics.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScriptLanguage {
    Stata,
    Spss,
    Eviews,
}

impl ScriptLanguage {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "stata" => Some(Self::Stata),
            "spss" => Some(Self::Spss),
            "eviews" => Some(Self::Eviews),
            _ => None,
        }
    }
}
