pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridRowsChangedOut {
    /// The number of this change.
    #[serde(default)]
    pub change: i64,
    /// The rows that changed. One that was so already is left out.
    #[serde(default)]
    pub row_ids: Vec<String>,
}

impl GridRowsChangedOut {
    pub fn builder() -> GridRowsChangedOutBuilder {
        <GridRowsChangedOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowsChangedOutBuilder {
    change: Option<i64>,
    row_ids: Option<Vec<String>>,
}

impl GridRowsChangedOutBuilder {
    pub fn change(mut self, value: i64) -> Self {
        self.change = Some(value);
        self
    }

    pub fn row_ids(mut self, value: Vec<String>) -> Self {
        self.row_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRowsChangedOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change`](GridRowsChangedOutBuilder::change)
    /// - [`row_ids`](GridRowsChangedOutBuilder::row_ids)
    pub fn build(self) -> Result<GridRowsChangedOut, BuildError> {
        Ok(GridRowsChangedOut {
            change: self.change.ok_or_else(|| BuildError::missing_field("change"))?,
            row_ids: self.row_ids.ok_or_else(|| BuildError::missing_field("row_ids"))?,
        })
    }
}
