pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridCriterionOut {
    /// The criterion's id.
    #[serde(default)]
    pub id: String,
    /// What a row has to be.
    #[serde(default)]
    pub text: String,
    /// Names the wording asked now. An answer with another `wording_id` answered an earlier one.
    #[serde(default)]
    pub wording_id: String,
}

impl GridCriterionOut {
    pub fn builder() -> GridCriterionOutBuilder {
        <GridCriterionOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridCriterionOutBuilder {
    id: Option<String>,
    text: Option<String>,
    wording_id: Option<String>,
}

impl GridCriterionOutBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn wording_id(mut self, value: impl Into<String>) -> Self {
        self.wording_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridCriterionOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GridCriterionOutBuilder::id)
    /// - [`text`](GridCriterionOutBuilder::text)
    /// - [`wording_id`](GridCriterionOutBuilder::wording_id)
    pub fn build(self) -> Result<GridCriterionOut, BuildError> {
        Ok(GridCriterionOut {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            wording_id: self.wording_id.ok_or_else(|| BuildError::missing_field("wording_id"))?,
        })
    }
}
