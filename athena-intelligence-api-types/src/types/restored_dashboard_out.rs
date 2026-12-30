pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RestoredDashboardOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// False when the dashboard already held exactly that.
    #[serde(default)]
    pub changed: bool,
    /// The version that holds the dashboard as it was before: restore it to undo this. Null when nothing changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_version_id: Option<String>,
}

impl RestoredDashboardOut {
    pub fn builder() -> RestoredDashboardOutBuilder {
        <RestoredDashboardOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RestoredDashboardOutBuilder {
    asset_id: Option<String>,
    changed: Option<bool>,
    kept_version_id: Option<String>,
}

impl RestoredDashboardOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn changed(mut self, value: bool) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn kept_version_id(mut self, value: impl Into<String>) -> Self {
        self.kept_version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RestoredDashboardOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](RestoredDashboardOutBuilder::asset_id)
    /// - [`changed`](RestoredDashboardOutBuilder::changed)
    pub fn build(self) -> Result<RestoredDashboardOut, BuildError> {
        Ok(RestoredDashboardOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            changed: self.changed.ok_or_else(|| BuildError::missing_field("changed"))?,
            kept_version_id: self.kept_version_id,
        })
    }
}
