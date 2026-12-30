pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_repositories
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListRepositoriesQueryRequest {
    /// The workspace of the repositories.
    #[serde(default)]
    pub workspace_id: String,
    /// How many repositories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next_page_token of the page before, for the next one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

impl ListRepositoriesQueryRequest {
    pub fn builder() -> ListRepositoriesQueryRequestBuilder {
        <ListRepositoriesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListRepositoriesQueryRequestBuilder {
    workspace_id: Option<String>,
    limit: Option<i64>,
    page_token: Option<String>,
}

impl ListRepositoriesQueryRequestBuilder {
    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: impl Into<String>) -> Self {
        self.page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListRepositoriesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspace_id`](ListRepositoriesQueryRequestBuilder::workspace_id)
    pub fn build(self) -> Result<ListRepositoriesQueryRequest, BuildError> {
        Ok(ListRepositoriesQueryRequest {
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
            limit: self.limit,
            page_token: self.page_token,
        })
    }
}

