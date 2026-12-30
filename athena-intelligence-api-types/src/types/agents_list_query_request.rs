pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentsListQueryRequest {
    /// Words to find in names and tags: every one must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only agents these users made: user ids, or `me`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Vec<String>>,
    /// Only the caller's own favorites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favorites_only: Option<bool>,
    /// What to order by. `title` is the name; `relevance` puts the best match for `query` first, whichever the direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<ListAgentsRequestSortBy>,
    /// `desc`: the newest, or the last by name, first. `updated_at` takes no other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<ListAgentsRequestSortDirection>,
    /// How many agents to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// `next_cursor` of the page before, with the same filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The workspace whose agents to list; the caller must be a member. Left out, the one the person has selected in Athena.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

impl AgentsListQueryRequest {
    pub fn builder() -> AgentsListQueryRequestBuilder {
        <AgentsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentsListQueryRequestBuilder {
    query: Option<String>,
    created_by: Option<Vec<String>>,
    favorites_only: Option<bool>,
    sort_by: Option<ListAgentsRequestSortBy>,
    sort_direction: Option<ListAgentsRequestSortDirection>,
    limit: Option<i64>,
    cursor: Option<String>,
    workspace_id: Option<String>,
}

impl AgentsListQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn created_by(mut self, value: Vec<String>) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn favorites_only(mut self, value: bool) -> Self {
        self.favorites_only = Some(value);
        self
    }

    pub fn sort_by(mut self, value: ListAgentsRequestSortBy) -> Self {
        self.sort_by = Some(value);
        self
    }

    pub fn sort_direction(mut self, value: ListAgentsRequestSortDirection) -> Self {
        self.sort_direction = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgentsListQueryRequest`].
    pub fn build(self) -> Result<AgentsListQueryRequest, BuildError> {
        Ok(AgentsListQueryRequest {
            query: self.query,
            created_by: self.created_by,
            favorites_only: self.favorites_only,
            sort_by: self.sort_by,
            sort_direction: self.sort_direction,
            limit: self.limit,
            cursor: self.cursor,
            workspace_id: self.workspace_id,
        })
    }
}

