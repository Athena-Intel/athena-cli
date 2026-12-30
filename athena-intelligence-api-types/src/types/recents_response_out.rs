pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The assets the caller opened last.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecentsResponseOut {
    /// The assets, the one opened last first.
    #[serde(default)]
    pub items: Vec<RecentAssetOut>,
}

impl RecentsResponseOut {
    pub fn builder() -> RecentsResponseOutBuilder {
        <RecentsResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecentsResponseOutBuilder {
    items: Option<Vec<RecentAssetOut>>,
}

impl RecentsResponseOutBuilder {
    pub fn items(mut self, value: Vec<RecentAssetOut>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecentsResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](RecentsResponseOutBuilder::items)
    pub fn build(self) -> Result<RecentsResponseOut, BuildError> {
        Ok(RecentsResponseOut {
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
