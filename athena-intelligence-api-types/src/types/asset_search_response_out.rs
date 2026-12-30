pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One page of the assets that match.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssetSearchResponseOut {
    /// Whether more assets match.
    #[serde(default)]
    pub has_more: bool,
    /// The assets, in the order asked.
    #[serde(default)]
    pub items: Vec<FoundAssetOut>,
    /// Send it as `cursor` for the next page; null on the last one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl AssetSearchResponseOut {
    pub fn builder() -> AssetSearchResponseOutBuilder {
        <AssetSearchResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetSearchResponseOutBuilder {
    has_more: Option<bool>,
    items: Option<Vec<FoundAssetOut>>,
    next_cursor: Option<String>,
}

impl AssetSearchResponseOutBuilder {
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<FoundAssetOut>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AssetSearchResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`has_more`](AssetSearchResponseOutBuilder::has_more)
    /// - [`items`](AssetSearchResponseOutBuilder::items)
    pub fn build(self) -> Result<AssetSearchResponseOut, BuildError> {
        Ok(AssetSearchResponseOut {
            has_more: self.has_more.ok_or_else(|| BuildError::missing_field("has_more"))?,
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
            next_cursor: self.next_cursor,
        })
    }
}
