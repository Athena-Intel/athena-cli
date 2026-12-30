pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridCriterionIn {
    /// The criterion to change. Left out, a new one is added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Where it stands: the lowest comes first. A new one goes last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<f64>,
    /// What a row has to be.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl GridCriterionIn {
    pub fn builder() -> GridCriterionInBuilder {
        <GridCriterionInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridCriterionInBuilder {
    id: Option<String>,
    order: Option<f64>,
    text: Option<String>,
}

impl GridCriterionInBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn order(mut self, value: f64) -> Self {
        self.order = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridCriterionIn`].
    pub fn build(self) -> Result<GridCriterionIn, BuildError> {
        Ok(GridCriterionIn {
            id: self.id,
            order: self.order,
            text: self.text,
        })
    }
}
