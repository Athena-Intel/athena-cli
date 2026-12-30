pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SavedDashboardVersionOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// The new version's id.
    #[serde(default)]
    pub version_id: String,
}

impl SavedDashboardVersionOut {
    pub fn builder() -> SavedDashboardVersionOutBuilder {
        <SavedDashboardVersionOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedDashboardVersionOutBuilder {
    asset_id: Option<String>,
    name: Option<String>,
    version_id: Option<String>,
}

impl SavedDashboardVersionOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn version_id(mut self, value: impl Into<String>) -> Self {
        self.version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SavedDashboardVersionOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](SavedDashboardVersionOutBuilder::asset_id)
    /// - [`name`](SavedDashboardVersionOutBuilder::name)
    /// - [`version_id`](SavedDashboardVersionOutBuilder::version_id)
    pub fn build(self) -> Result<SavedDashboardVersionOut, BuildError> {
        Ok(SavedDashboardVersionOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            version_id: self.version_id.ok_or_else(|| BuildError::missing_field("version_id"))?,
        })
    }
}
