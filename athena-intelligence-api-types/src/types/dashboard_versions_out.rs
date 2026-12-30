pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DashboardVersionsOut {
    /// The newest first.
    #[serde(default)]
    pub items: Vec<DashboardVersionOut>,
}

impl DashboardVersionsOut {
    pub fn builder() -> DashboardVersionsOutBuilder {
        <DashboardVersionsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardVersionsOutBuilder {
    items: Option<Vec<DashboardVersionOut>>,
}

impl DashboardVersionsOutBuilder {
    pub fn items(mut self, value: Vec<DashboardVersionOut>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DashboardVersionsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](DashboardVersionsOutBuilder::items)
    pub fn build(self) -> Result<DashboardVersionsOut, BuildError> {
        Ok(DashboardVersionsOut {
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
