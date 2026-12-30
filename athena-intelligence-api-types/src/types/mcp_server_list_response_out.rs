pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The MCP servers a workspace offers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct McpServerListResponseOut {
    /// The servers.
    #[serde(default)]
    pub items: Vec<McpServerOut>,
}

impl McpServerListResponseOut {
    pub fn builder() -> McpServerListResponseOutBuilder {
        <McpServerListResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct McpServerListResponseOutBuilder {
    items: Option<Vec<McpServerOut>>,
}

impl McpServerListResponseOutBuilder {
    pub fn items(mut self, value: Vec<McpServerOut>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`McpServerListResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](McpServerListResponseOutBuilder::items)
    pub fn build(self) -> Result<McpServerListResponseOut, BuildError> {
        Ok(McpServerListResponseOut {
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
