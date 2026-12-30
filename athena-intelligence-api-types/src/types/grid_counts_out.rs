pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridCountsOut {
    /// Rows that meet every criterion.
    #[serde(default)]
    pub matching: i64,
    /// Rows that miss a criterion, meet one only in part, or where it couldn't be told.
    #[serde(default)]
    pub not_matching: i64,
    /// The rows the Grid shows.
    #[serde(default)]
    pub total: i64,
    /// Rows with a criterion nobody has answered yet.
    #[serde(default)]
    pub unchecked: i64,
}

impl GridCountsOut {
    pub fn builder() -> GridCountsOutBuilder {
        <GridCountsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridCountsOutBuilder {
    matching: Option<i64>,
    not_matching: Option<i64>,
    total: Option<i64>,
    unchecked: Option<i64>,
}

impl GridCountsOutBuilder {
    pub fn matching(mut self, value: i64) -> Self {
        self.matching = Some(value);
        self
    }

    pub fn not_matching(mut self, value: i64) -> Self {
        self.not_matching = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn unchecked(mut self, value: i64) -> Self {
        self.unchecked = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridCountsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`matching`](GridCountsOutBuilder::matching)
    /// - [`not_matching`](GridCountsOutBuilder::not_matching)
    /// - [`total`](GridCountsOutBuilder::total)
    /// - [`unchecked`](GridCountsOutBuilder::unchecked)
    pub fn build(self) -> Result<GridCountsOut, BuildError> {
        Ok(GridCountsOut {
            matching: self.matching.ok_or_else(|| BuildError::missing_field("matching"))?,
            not_matching: self.not_matching.ok_or_else(|| BuildError::missing_field("not_matching"))?,
            total: self.total.ok_or_else(|| BuildError::missing_field("total"))?,
            unchecked: self.unchecked.ok_or_else(|| BuildError::missing_field("unchecked"))?,
        })
    }
}
