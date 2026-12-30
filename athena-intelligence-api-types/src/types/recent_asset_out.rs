pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An asset the caller opened.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecentAssetOut {
    /// The asset's type, such as `spreadsheet`.
    #[serde(default)]
    pub asset_type: String,
    /// The type an uploaded file was converted to, if it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_type: Option<String>,
    /// The asset's id.
    #[serde(default)]
    pub id: String,
    /// When the caller last opened it.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub last_opened_at: DateTime<FixedOffset>,
    /// The asset's media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// The asset's title.
    #[serde(default)]
    pub title: String,
    /// When the asset last changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl RecentAssetOut {
    pub fn builder() -> RecentAssetOutBuilder {
        <RecentAssetOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecentAssetOutBuilder {
    asset_type: Option<String>,
    converted_type: Option<String>,
    id: Option<String>,
    last_opened_at: Option<DateTime<FixedOffset>>,
    media_type: Option<String>,
    title: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl RecentAssetOutBuilder {
    pub fn asset_type(mut self, value: impl Into<String>) -> Self {
        self.asset_type = Some(value.into());
        self
    }

    pub fn converted_type(mut self, value: impl Into<String>) -> Self {
        self.converted_type = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn last_opened_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_opened_at = Some(value);
        self
    }

    pub fn media_type(mut self, value: impl Into<String>) -> Self {
        self.media_type = Some(value.into());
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

    /// Consumes the builder and constructs a [`RecentAssetOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_type`](RecentAssetOutBuilder::asset_type)
    /// - [`id`](RecentAssetOutBuilder::id)
    /// - [`last_opened_at`](RecentAssetOutBuilder::last_opened_at)
    /// - [`title`](RecentAssetOutBuilder::title)
    pub fn build(self) -> Result<RecentAssetOut, BuildError> {
        Ok(RecentAssetOut {
            asset_type: self.asset_type.ok_or_else(|| BuildError::missing_field("asset_type"))?,
            converted_type: self.converted_type,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            last_opened_at: self.last_opened_at.ok_or_else(|| BuildError::missing_field("last_opened_at"))?,
            media_type: self.media_type,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            updated_at: self.updated_at,
        })
    }
}
