pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One column of an exported file.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SemanticModelExportColumnIn {
    /// The column's first row
    #[serde(default)]
    pub heading: String,
    /// A measure or dimension the request names; a time dimension with a granularity is "<dimension>.<granularity>"
    #[serde(default)]
    pub key: String,
    /// Excel number format for the column, e.g. "#,##0.00". An XLSX takes any. A CSV follows currency signs and a percent sign around digits with decimals, without thousands separators, and otherwise writes the engine's digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_format: Option<String>,
}

impl SemanticModelExportColumnIn {
    pub fn builder() -> SemanticModelExportColumnInBuilder {
        <SemanticModelExportColumnInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SemanticModelExportColumnInBuilder {
    heading: Option<String>,
    key: Option<String>,
    number_format: Option<String>,
}

impl SemanticModelExportColumnInBuilder {
    pub fn heading(mut self, value: impl Into<String>) -> Self {
        self.heading = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn number_format(mut self, value: impl Into<String>) -> Self {
        self.number_format = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SemanticModelExportColumnIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`heading`](SemanticModelExportColumnInBuilder::heading)
    /// - [`key`](SemanticModelExportColumnInBuilder::key)
    pub fn build(self) -> Result<SemanticModelExportColumnIn, BuildError> {
        Ok(SemanticModelExportColumnIn {
            heading: self.heading.ok_or_else(|| BuildError::missing_field("heading"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            number_format: self.number_format,
        })
    }
}
