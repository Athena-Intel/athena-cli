pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridAnswerHistoryOut {
    /// The newest first.
    #[serde(default)]
    pub items: Vec<GridPastAnswerOut>,
}

impl GridAnswerHistoryOut {
    pub fn builder() -> GridAnswerHistoryOutBuilder {
        <GridAnswerHistoryOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridAnswerHistoryOutBuilder {
    items: Option<Vec<GridPastAnswerOut>>,
}

impl GridAnswerHistoryOutBuilder {
    pub fn items(mut self, value: Vec<GridPastAnswerOut>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridAnswerHistoryOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](GridAnswerHistoryOutBuilder::items)
    pub fn build(self) -> Result<GridAnswerHistoryOut, BuildError> {
        Ok(GridAnswerHistoryOut {
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
