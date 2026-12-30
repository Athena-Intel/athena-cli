pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GridRowFilterIn {
    /// A criterion's or column's id, or `title` for the row itself.
    #[serde(default)]
    pub by: String,
    /// How to compare. A criterion is compared by verdict.
    pub op: GridRowFilterInOp,
    /// What to compare with. A list, with `is`, is any of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<GridRowFilterInValue>,
}

impl GridRowFilterIn {
    pub fn builder() -> GridRowFilterInBuilder {
        <GridRowFilterInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowFilterInBuilder {
    by: Option<String>,
    op: Option<GridRowFilterInOp>,
    value: Option<GridRowFilterInValue>,
}

impl GridRowFilterInBuilder {
    pub fn by(mut self, value: impl Into<String>) -> Self {
        self.by = Some(value.into());
        self
    }

    pub fn op(mut self, value: GridRowFilterInOp) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: GridRowFilterInValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRowFilterIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by`](GridRowFilterInBuilder::by)
    /// - [`op`](GridRowFilterInBuilder::op)
    pub fn build(self) -> Result<GridRowFilterIn, BuildError> {
        Ok(GridRowFilterIn {
            by: self.by.ok_or_else(|| BuildError::missing_field("by"))?,
            op: self.op.ok_or_else(|| BuildError::missing_field("op"))?,
            value: self.value,
        })
    }
}
