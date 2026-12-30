pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list_changes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListChangesQueryRequest {
    /// The `change` you last read.
    #[serde(default)]
    pub since: i64,
}

impl ListChangesQueryRequest {
    pub fn builder() -> ListChangesQueryRequestBuilder {
        <ListChangesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListChangesQueryRequestBuilder {
    since: Option<i64>,
}

impl ListChangesQueryRequestBuilder {
    pub fn since(mut self, value: i64) -> Self {
        self.since = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListChangesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`since`](ListChangesQueryRequestBuilder::since)
    pub fn build(self) -> Result<ListChangesQueryRequest, BuildError> {
        Ok(ListChangesQueryRequest {
            since: self.since.ok_or_else(|| BuildError::missing_field("since"))?,
        })
    }
}

