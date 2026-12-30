pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Who created an asset.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssetCreatorOut {
    /// The address of their picture, if they have one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// Their user id.
    #[serde(default)]
    pub id: String,
    /// Their name, or their email when they have none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl AssetCreatorOut {
    pub fn builder() -> AssetCreatorOutBuilder {
        <AssetCreatorOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetCreatorOutBuilder {
    avatar_url: Option<String>,
    id: Option<String>,
    name: Option<String>,
}

impl AssetCreatorOutBuilder {
    pub fn avatar_url(mut self, value: impl Into<String>) -> Self {
        self.avatar_url = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AssetCreatorOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AssetCreatorOutBuilder::id)
    pub fn build(self) -> Result<AssetCreatorOut, BuildError> {
        Ok(AssetCreatorOut {
            avatar_url: self.avatar_url,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
        })
    }
}
