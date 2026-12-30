pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublishedDashboardOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// Until now viewers saw each change as it was saved.
    #[serde(default)]
    pub first_publication: bool,
    /// When it was published (ISO 8601).
    #[serde(default)]
    pub published_at: String,
    /// The version viewers see now.
    #[serde(default)]
    pub published_version_id: String,
    /// Its number: one more for every publish.
    #[serde(default)]
    pub published_version_number: i64,
    /// With `version_id`: the number that version had before, where it is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub republished_version_number: Option<i64>,
}

impl PublishedDashboardOut {
    pub fn builder() -> PublishedDashboardOutBuilder {
        <PublishedDashboardOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublishedDashboardOutBuilder {
    asset_id: Option<String>,
    first_publication: Option<bool>,
    published_at: Option<String>,
    published_version_id: Option<String>,
    published_version_number: Option<i64>,
    republished_version_number: Option<i64>,
}

impl PublishedDashboardOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn first_publication(mut self, value: bool) -> Self {
        self.first_publication = Some(value);
        self
    }

    pub fn published_at(mut self, value: impl Into<String>) -> Self {
        self.published_at = Some(value.into());
        self
    }

    pub fn published_version_id(mut self, value: impl Into<String>) -> Self {
        self.published_version_id = Some(value.into());
        self
    }

    pub fn published_version_number(mut self, value: i64) -> Self {
        self.published_version_number = Some(value);
        self
    }

    pub fn republished_version_number(mut self, value: i64) -> Self {
        self.republished_version_number = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublishedDashboardOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](PublishedDashboardOutBuilder::asset_id)
    /// - [`first_publication`](PublishedDashboardOutBuilder::first_publication)
    /// - [`published_at`](PublishedDashboardOutBuilder::published_at)
    /// - [`published_version_id`](PublishedDashboardOutBuilder::published_version_id)
    /// - [`published_version_number`](PublishedDashboardOutBuilder::published_version_number)
    pub fn build(self) -> Result<PublishedDashboardOut, BuildError> {
        Ok(PublishedDashboardOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            first_publication: self.first_publication.ok_or_else(|| BuildError::missing_field("first_publication"))?,
            published_at: self.published_at.ok_or_else(|| BuildError::missing_field("published_at"))?,
            published_version_id: self.published_version_id.ok_or_else(|| BuildError::missing_field("published_version_id"))?,
            published_version_number: self.published_version_number.ok_or_else(|| BuildError::missing_field("published_version_number"))?,
            republished_version_number: self.republished_version_number,
        })
    }
}
