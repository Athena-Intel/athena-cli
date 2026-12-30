pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether an asset is one of the caller's favorites, after the write.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FavoriteResponseOut {
    /// The asset's id.
    #[serde(default)]
    pub asset_id: String,
    /// Whether the asset is one of the caller's favorites.
    #[serde(default)]
    pub is_favorited: bool,
}

impl FavoriteResponseOut {
    pub fn builder() -> FavoriteResponseOutBuilder {
        <FavoriteResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FavoriteResponseOutBuilder {
    asset_id: Option<String>,
    is_favorited: Option<bool>,
}

impl FavoriteResponseOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn is_favorited(mut self, value: bool) -> Self {
        self.is_favorited = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FavoriteResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](FavoriteResponseOutBuilder::asset_id)
    /// - [`is_favorited`](FavoriteResponseOutBuilder::is_favorited)
    pub fn build(self) -> Result<FavoriteResponseOut, BuildError> {
        Ok(FavoriteResponseOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            is_favorited: self.is_favorited.ok_or_else(|| BuildError::missing_field("is_favorited"))?,
        })
    }
}
