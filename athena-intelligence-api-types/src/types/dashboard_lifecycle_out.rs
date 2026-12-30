pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DashboardLifecycleOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// Whether this call changed it.
    #[serde(default)]
    pub changed: bool,
    /// The one it is in now.
    pub lifecycle: DashboardLifecycleOutLifecycle,
}

impl DashboardLifecycleOut {
    pub fn builder() -> DashboardLifecycleOutBuilder {
        <DashboardLifecycleOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardLifecycleOutBuilder {
    asset_id: Option<String>,
    changed: Option<bool>,
    lifecycle: Option<DashboardLifecycleOutLifecycle>,
}

impl DashboardLifecycleOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn changed(mut self, value: bool) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn lifecycle(mut self, value: DashboardLifecycleOutLifecycle) -> Self {
        self.lifecycle = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DashboardLifecycleOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](DashboardLifecycleOutBuilder::asset_id)
    /// - [`changed`](DashboardLifecycleOutBuilder::changed)
    /// - [`lifecycle`](DashboardLifecycleOutBuilder::lifecycle)
    pub fn build(self) -> Result<DashboardLifecycleOut, BuildError> {
        Ok(DashboardLifecycleOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            changed: self.changed.ok_or_else(|| BuildError::missing_field("changed"))?,
            lifecycle: self.lifecycle.ok_or_else(|| BuildError::missing_field("lifecycle"))?,
        })
    }
}
