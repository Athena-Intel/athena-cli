pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A row written above the headings or below the data, e.g. totals or a note.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SemanticModelExportRowIn {
    /// Bold cells in an XLSX
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    /// Left to right from the first column; no more than the file has. An empty list is a blank row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cells: Option<Vec<Option<SemanticModelExportRowInCellsItem>>>,
}

impl SemanticModelExportRowIn {
    pub fn builder() -> SemanticModelExportRowInBuilder {
        <SemanticModelExportRowInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SemanticModelExportRowInBuilder {
    bold: Option<bool>,
    cells: Option<Vec<Option<SemanticModelExportRowInCellsItem>>>,
}

impl SemanticModelExportRowInBuilder {
    pub fn bold(mut self, value: bool) -> Self {
        self.bold = Some(value);
        self
    }

    pub fn cells(mut self, value: Vec<Option<SemanticModelExportRowInCellsItem>>) -> Self {
        self.cells = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SemanticModelExportRowIn`].
    pub fn build(self) -> Result<SemanticModelExportRowIn, BuildError> {
        Ok(SemanticModelExportRowIn {
            bold: self.bold,
            cells: self.cells,
        })
    }
}
