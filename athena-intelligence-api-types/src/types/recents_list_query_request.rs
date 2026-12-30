pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecentsListQueryRequest {
    /// The workspace whose assets to list. Left out, the one the person has selected in Athena.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    /// How many assets to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl RecentsListQueryRequest {
    pub fn builder() -> RecentsListQueryRequestBuilder {
        <RecentsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecentsListQueryRequestBuilder {
    workspace_id: Option<String>,
    limit: Option<i64>,
}

impl RecentsListQueryRequestBuilder {
    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecentsListQueryRequest`].
    pub fn build(self) -> Result<RecentsListQueryRequest, BuildError> {
        Ok(RecentsListQueryRequest {
            workspace_id: self.workspace_id,
            limit: self.limit,
        })
    }
}

