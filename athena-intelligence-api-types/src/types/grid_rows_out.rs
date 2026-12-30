pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridRowsOut {
    /// The number of the Grid's last change when this was read. Send it as `since` to read what changed after it.
    #[serde(default)]
    pub change: i64,
    /// This page of rows, in order.
    #[serde(default)]
    pub rows: Vec<GridRowOut>,
    /// The rows that fit, on every page together.
    #[serde(default)]
    pub total: i64,
}

impl GridRowsOut {
    pub fn builder() -> GridRowsOutBuilder {
        <GridRowsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowsOutBuilder {
    change: Option<i64>,
    rows: Option<Vec<GridRowOut>>,
    total: Option<i64>,
}

impl GridRowsOutBuilder {
    pub fn change(mut self, value: i64) -> Self {
        self.change = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<GridRowOut>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRowsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change`](GridRowsOutBuilder::change)
    /// - [`rows`](GridRowsOutBuilder::rows)
    /// - [`total`](GridRowsOutBuilder::total)
    pub fn build(self) -> Result<GridRowsOut, BuildError> {
        Ok(GridRowsOut {
            change: self.change.ok_or_else(|| BuildError::missing_field("change"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            total: self.total.ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
