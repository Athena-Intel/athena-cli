pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridRowIdsIn {
    /// The rows, by id.
    #[serde(default)]
    pub row_ids: Vec<String>,
}

impl GridRowIdsIn {
    pub fn builder() -> GridRowIdsInBuilder {
        <GridRowIdsInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowIdsInBuilder {
    row_ids: Option<Vec<String>>,
}

impl GridRowIdsInBuilder {
    pub fn row_ids(mut self, value: Vec<String>) -> Self {
        self.row_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRowIdsIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`row_ids`](GridRowIdsInBuilder::row_ids)
    pub fn build(self) -> Result<GridRowIdsIn, BuildError> {
        Ok(GridRowIdsIn {
            row_ids: self.row_ids.ok_or_else(|| BuildError::missing_field("row_ids"))?,
        })
    }
}
