pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridRowSortIn {
    /// A criterion's or column's id, `title`, or `position` for the order rows were found in.
    #[serde(default)]
    pub by: String,
    /// From the last to the first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descending: Option<bool>,
}

impl GridRowSortIn {
    pub fn builder() -> GridRowSortInBuilder {
        <GridRowSortInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowSortInBuilder {
    by: Option<String>,
    descending: Option<bool>,
}

impl GridRowSortInBuilder {
    pub fn by(mut self, value: impl Into<String>) -> Self {
        self.by = Some(value.into());
        self
    }

    pub fn descending(mut self, value: bool) -> Self {
        self.descending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRowSortIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by`](GridRowSortInBuilder::by)
    pub fn build(self) -> Result<GridRowSortIn, BuildError> {
        Ok(GridRowSortIn {
            by: self.by.ok_or_else(|| BuildError::missing_field("by"))?,
            descending: self.descending,
        })
    }
}
