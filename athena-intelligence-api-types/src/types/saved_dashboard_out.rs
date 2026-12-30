pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SavedDashboardOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// The dashboard after the save. A draft also holds what other people changed in it meanwhile.
    #[serde(default)]
    pub definition: HashMap<String, serde_json::Value>,
    /// Whether the draft differs from what viewers see. Null when `live`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_unpublished_changes: Option<bool>,
    /// How the dashboard is laid out, which says what `definition` holds. `panels`: panels that query a semantic model. `grid`: figures on a grid. `spec`: a layout of components with shared state.
    pub layout: SavedDashboardOutLayout,
    /// Where the change is now. `live`: everybody sees it. `draft`: viewers see it once somebody publishes.
    pub state: SavedDashboardOutState,
}

impl SavedDashboardOut {
    pub fn builder() -> SavedDashboardOutBuilder {
        <SavedDashboardOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedDashboardOutBuilder {
    asset_id: Option<String>,
    definition: Option<HashMap<String, serde_json::Value>>,
    has_unpublished_changes: Option<bool>,
    layout: Option<SavedDashboardOutLayout>,
    state: Option<SavedDashboardOutState>,
}

impl SavedDashboardOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn has_unpublished_changes(mut self, value: bool) -> Self {
        self.has_unpublished_changes = Some(value);
        self
    }

    pub fn layout(mut self, value: SavedDashboardOutLayout) -> Self {
        self.layout = Some(value);
        self
    }

    pub fn state(mut self, value: SavedDashboardOutState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SavedDashboardOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](SavedDashboardOutBuilder::asset_id)
    /// - [`definition`](SavedDashboardOutBuilder::definition)
    /// - [`layout`](SavedDashboardOutBuilder::layout)
    /// - [`state`](SavedDashboardOutBuilder::state)
    pub fn build(self) -> Result<SavedDashboardOut, BuildError> {
        Ok(SavedDashboardOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            definition: self.definition.ok_or_else(|| BuildError::missing_field("definition"))?,
            has_unpublished_changes: self.has_unpublished_changes,
            layout: self.layout.ok_or_else(|| BuildError::missing_field("layout"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
