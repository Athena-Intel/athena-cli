pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridChangedOut {
    /// The number of this change.
    #[serde(default)]
    pub change: i64,
}

impl GridChangedOut {
    pub fn builder() -> GridChangedOutBuilder {
        <GridChangedOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridChangedOutBuilder {
    change: Option<i64>,
}

impl GridChangedOutBuilder {
    pub fn change(mut self, value: i64) -> Self {
        self.change = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridChangedOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change`](GridChangedOutBuilder::change)
    pub fn build(self) -> Result<GridChangedOut, BuildError> {
        Ok(GridChangedOut {
            change: self.change.ok_or_else(|| BuildError::missing_field("change"))?,
        })
    }
}
