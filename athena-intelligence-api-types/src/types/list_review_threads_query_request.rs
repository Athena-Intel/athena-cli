pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_review_threads
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListReviewThreadsQueryRequest {
    /// How many threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next_page_token of the page before, for the next one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

impl ListReviewThreadsQueryRequest {
    pub fn builder() -> ListReviewThreadsQueryRequestBuilder {
        <ListReviewThreadsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListReviewThreadsQueryRequestBuilder {
    limit: Option<i64>,
    page_token: Option<String>,
}

impl ListReviewThreadsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: impl Into<String>) -> Self {
        self.page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListReviewThreadsQueryRequest`].
    pub fn build(self) -> Result<ListReviewThreadsQueryRequest, BuildError> {
        Ok(ListReviewThreadsQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
        })
    }
}

