pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveDashboardIn {
    /// The whole dashboard as it should be, in the shape it was read.
    #[serde(default)]
    pub definition: HashMap<String, serde_json::Value>,
    /// How the dashboard is laid out, which says what `definition` holds. `panels`: panels that query a semantic model. `grid`: figures on a grid. `spec`: a layout of components with shared state.
    pub layout: SaveDashboardInLayout,
    /// The `definition` of that answer, unchanged; null when the dashboard held nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_definition: Option<HashMap<String, serde_json::Value>>,
    /// The `state` of the answer the change was made from. The save is refused when it would go somewhere else: `published` is never saved over.
    pub read_state: SaveDashboardInReadState,
}

impl SaveDashboardIn {
    pub fn builder() -> SaveDashboardInBuilder {
        <SaveDashboardInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SaveDashboardInBuilder {
    definition: Option<HashMap<String, serde_json::Value>>,
    layout: Option<SaveDashboardInLayout>,
    read_definition: Option<HashMap<String, serde_json::Value>>,
    read_state: Option<SaveDashboardInReadState>,
}

impl SaveDashboardInBuilder {
    pub fn definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn layout(mut self, value: SaveDashboardInLayout) -> Self {
        self.layout = Some(value);
        self
    }

    pub fn read_definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.read_definition = Some(value);
        self
    }

    pub fn read_state(mut self, value: SaveDashboardInReadState) -> Self {
        self.read_state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SaveDashboardIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`definition`](SaveDashboardInBuilder::definition)
    /// - [`layout`](SaveDashboardInBuilder::layout)
    /// - [`read_state`](SaveDashboardInBuilder::read_state)
    pub fn build(self) -> Result<SaveDashboardIn, BuildError> {
        Ok(SaveDashboardIn {
            definition: self.definition.ok_or_else(|| BuildError::missing_field("definition"))?,
            layout: self.layout.ok_or_else(|| BuildError::missing_field("layout"))?,
            read_definition: self.read_definition,
            read_state: self.read_state.ok_or_else(|| BuildError::missing_field("read_state"))?,
        })
    }
}

