pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct McpServersListQueryRequest {
    /// The workspace whose servers to list; the caller must be a member.
    #[serde(default)]
    pub workspace_id: String,
}

impl McpServersListQueryRequest {
    pub fn builder() -> McpServersListQueryRequestBuilder {
        <McpServersListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct McpServersListQueryRequestBuilder {
    workspace_id: Option<String>,
}

impl McpServersListQueryRequestBuilder {
    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`McpServersListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspace_id`](McpServersListQueryRequestBuilder::workspace_id)
    pub fn build(self) -> Result<McpServersListQueryRequest, BuildError> {
        Ok(McpServersListQueryRequest {
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
        })
    }
}

