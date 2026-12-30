pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_commits
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListCommitsQueryRequest {
    /// How many commits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next_page_token of the page before, for the next one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

impl ListCommitsQueryRequest {
    pub fn builder() -> ListCommitsQueryRequestBuilder {
        <ListCommitsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListCommitsQueryRequestBuilder {
    limit: Option<i64>,
    page_token: Option<String>,
}

impl ListCommitsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: impl Into<String>) -> Self {
        self.page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListCommitsQueryRequest`].
    pub fn build(self) -> Result<ListCommitsQueryRequest, BuildError> {
        Ok(ListCommitsQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
        })
    }
}

