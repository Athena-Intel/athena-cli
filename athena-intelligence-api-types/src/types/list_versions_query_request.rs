pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_versions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListVersionsQueryRequest {
    /// Whether to list the ones kept by themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_autosaves: Option<bool>,
    /// The most to list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl ListVersionsQueryRequest {
    pub fn builder() -> ListVersionsQueryRequestBuilder {
        <ListVersionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVersionsQueryRequestBuilder {
    include_autosaves: Option<bool>,
    limit: Option<i64>,
}

impl ListVersionsQueryRequestBuilder {
    pub fn include_autosaves(mut self, value: bool) -> Self {
        self.include_autosaves = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListVersionsQueryRequest`].
    pub fn build(self) -> Result<ListVersionsQueryRequest, BuildError> {
        Ok(ListVersionsQueryRequest {
            include_autosaves: self.include_autosaves,
            limit: self.limit,
        })
    }
}

