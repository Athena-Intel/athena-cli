pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An asset the caller can open.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FoundAssetOut {
    /// The asset's type, such as `spreadsheet`.
    #[serde(default)]
    pub asset_type: String,
    /// The type an uploaded file was converted to, if it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_type: Option<String>,
    /// When it was made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// Who created it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<AssetCreatorOut>,
    /// The shared drive it is in, at its top or in a folder of it. Null when it is in none, as everything in a My Drive or in the Workspace Drive is, and in one the caller has no role in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_id: Option<String>,
    /// The asset's id.
    #[serde(default)]
    pub id: String,
    /// Whether it is one of the caller's favorites.
    #[serde(default)]
    pub is_favorited: bool,
    /// The asset's media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// The folder it is in; null in no folder, such as at the top of a drive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_folder_id: Option<String>,
    /// The start of its summary, up to 280 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Its tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// The asset's title.
    #[serde(default)]
    pub title: String,
    /// When it last changed, as this caller is told it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl FoundAssetOut {
    pub fn builder() -> FoundAssetOutBuilder {
        <FoundAssetOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FoundAssetOutBuilder {
    asset_type: Option<String>,
    converted_type: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    created_by: Option<AssetCreatorOut>,
    drive_id: Option<String>,
    id: Option<String>,
    is_favorited: Option<bool>,
    media_type: Option<String>,
    parent_folder_id: Option<String>,
    summary: Option<String>,
    tags: Option<Vec<String>>,
    title: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl FoundAssetOutBuilder {
    pub fn asset_type(mut self, value: impl Into<String>) -> Self {
        self.asset_type = Some(value.into());
        self
    }

    pub fn converted_type(mut self, value: impl Into<String>) -> Self {
        self.converted_type = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: AssetCreatorOut) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn drive_id(mut self, value: impl Into<String>) -> Self {
        self.drive_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_favorited(mut self, value: bool) -> Self {
        self.is_favorited = Some(value);
        self
    }

    pub fn media_type(mut self, value: impl Into<String>) -> Self {
        self.media_type = Some(value.into());
        self
    }

    pub fn parent_folder_id(mut self, value: impl Into<String>) -> Self {
        self.parent_folder_id = Some(value.into());
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FoundAssetOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_type`](FoundAssetOutBuilder::asset_type)
    /// - [`id`](FoundAssetOutBuilder::id)
    /// - [`is_favorited`](FoundAssetOutBuilder::is_favorited)
    /// - [`tags`](FoundAssetOutBuilder::tags)
    /// - [`title`](FoundAssetOutBuilder::title)
    pub fn build(self) -> Result<FoundAssetOut, BuildError> {
        Ok(FoundAssetOut {
            asset_type: self.asset_type.ok_or_else(|| BuildError::missing_field("asset_type"))?,
            converted_type: self.converted_type,
            created_at: self.created_at,
            created_by: self.created_by,
            drive_id: self.drive_id,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_favorited: self.is_favorited.ok_or_else(|| BuildError::missing_field("is_favorited"))?,
            media_type: self.media_type,
            parent_folder_id: self.parent_folder_id,
            summary: self.summary,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            updated_at: self.updated_at,
        })
    }
}
