pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DashboardOut {
    /// The dashboard's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// The dashboard itself: its panels, figures or components, and where each is. Null for a dashboard with nothing in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<HashMap<String, serde_json::Value>>,
    /// Whether the draft is anything else than what viewers see. Null unless `state` is `draft`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_unpublished_changes: Option<bool>,
    /// How the dashboard is laid out, which says what `definition` holds. `panels`: panels that query a semantic model. `grid`: figures on a grid. `spec`: a layout of components with shared state. Null for a dashboard with nothing in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<DashboardOutLayout>,
    /// `in_place`: people see each change as it is saved. `publish`: they see what was last published.
    pub lifecycle: DashboardOutLifecycle,
    /// The version viewers see. Null when the dashboard was never published. A dashboard put back to `in_place` keeps it and shows it to nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_version_id: Option<String>,
    /// That version's number, as people know it: v1, v2 and so on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_version_number: Option<i64>,
    /// Which state of the dashboard this is. `live`: it edits in place, or was never published, so this is what everybody sees and a save changes it for everybody. `draft`: it is published, and this is the draft beside it. `published`: what viewers see until somebody publishes again. Send it back as `read_state` with a save.
    pub state: DashboardOutState,
    /// The dashboard's title.
    #[serde(default)]
    pub title: String,
}

impl DashboardOut {
    pub fn builder() -> DashboardOutBuilder {
        <DashboardOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardOutBuilder {
    asset_id: Option<String>,
    definition: Option<HashMap<String, serde_json::Value>>,
    has_unpublished_changes: Option<bool>,
    layout: Option<DashboardOutLayout>,
    lifecycle: Option<DashboardOutLifecycle>,
    published_version_id: Option<String>,
    published_version_number: Option<i64>,
    state: Option<DashboardOutState>,
    title: Option<String>,
}

impl DashboardOutBuilder {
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

    pub fn layout(mut self, value: DashboardOutLayout) -> Self {
        self.layout = Some(value);
        self
    }

    pub fn lifecycle(mut self, value: DashboardOutLifecycle) -> Self {
        self.lifecycle = Some(value);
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

    pub fn state(mut self, value: DashboardOutState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DashboardOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](DashboardOutBuilder::asset_id)
    /// - [`lifecycle`](DashboardOutBuilder::lifecycle)
    /// - [`state`](DashboardOutBuilder::state)
    /// - [`title`](DashboardOutBuilder::title)
    pub fn build(self) -> Result<DashboardOut, BuildError> {
        Ok(DashboardOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            definition: self.definition,
            has_unpublished_changes: self.has_unpublished_changes,
            layout: self.layout,
            lifecycle: self.lifecycle.ok_or_else(|| BuildError::missing_field("lifecycle"))?,
            published_version_id: self.published_version_id,
            published_version_number: self.published_version_number,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
