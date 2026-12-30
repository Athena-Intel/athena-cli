pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_runs
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridsListRunsQueryRequest {
    /// The most to list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GridsListRunsQueryRequest {
    pub fn builder() -> GridsListRunsQueryRequestBuilder {
        <GridsListRunsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridsListRunsQueryRequestBuilder {
    limit: Option<i64>,
}

impl GridsListRunsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridsListRunsQueryRequest`].
    pub fn build(self) -> Result<GridsListRunsQueryRequest, BuildError> {
        Ok(GridsListRunsQueryRequest {
            limit: self.limit,
        })
    }
}

