pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridRunsOut {
    /// The newest first.
    #[serde(default)]
    pub items: Vec<GridRunOut>,
}

impl GridRunsOut {
    pub fn builder() -> GridRunsOutBuilder {
        <GridRunsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRunsOutBuilder {
    items: Option<Vec<GridRunOut>>,
}

impl GridRunsOutBuilder {
    pub fn items(mut self, value: Vec<GridRunOut>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRunsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](GridRunsOutBuilder::items)
    pub fn build(self) -> Result<GridRunsOut, BuildError> {
        Ok(GridRunsOut {
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
