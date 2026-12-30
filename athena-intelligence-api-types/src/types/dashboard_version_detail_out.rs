pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DashboardVersionDetailOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// The dashboard as it was then. Its figures and queries give today's numbers when they are drawn. Null for a version with nothing in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<HashMap<String, serde_json::Value>>,
    /// How the dashboard is laid out, which says what `definition` holds. `panels`: panels that query a semantic model. `grid`: figures on a grid. `spec`: a layout of components with shared state. Null for a version with nothing in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<DashboardVersionDetailOutLayout>,
    /// The version's id.
    #[serde(default)]
    pub version_id: String,
}

impl DashboardVersionDetailOut {
    pub fn builder() -> DashboardVersionDetailOutBuilder {
        <DashboardVersionDetailOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardVersionDetailOutBuilder {
    asset_id: Option<String>,
    definition: Option<HashMap<String, serde_json::Value>>,
    layout: Option<DashboardVersionDetailOutLayout>,
    version_id: Option<String>,
}

impl DashboardVersionDetailOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn layout(mut self, value: DashboardVersionDetailOutLayout) -> Self {
        self.layout = Some(value);
        self
    }

    pub fn version_id(mut self, value: impl Into<String>) -> Self {
        self.version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DashboardVersionDetailOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](DashboardVersionDetailOutBuilder::asset_id)
    /// - [`version_id`](DashboardVersionDetailOutBuilder::version_id)
    pub fn build(self) -> Result<DashboardVersionDetailOut, BuildError> {
        Ok(DashboardVersionDetailOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            definition: self.definition,
            layout: self.layout,
            version_id: self.version_id.ok_or_else(|| BuildError::missing_field("version_id"))?,
        })
    }
}
